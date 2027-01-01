package com.asterion.control;

import android.content.ContentResolver;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import java.io.*;
import java.util.ArrayList;
import java.util.List;

/** Only URIs selected through Android's document-tree picker are admitted. */
final class FolderDocuments implements FolderBundle.Destination {
    private static final String[] COLUMNS={
        DocumentsContract.Document.COLUMN_DOCUMENT_ID,
        DocumentsContract.Document.COLUMN_DISPLAY_NAME,
        DocumentsContract.Document.COLUMN_MIME_TYPE,
        DocumentsContract.Document.COLUMN_SIZE,
        DocumentsContract.Document.COLUMN_LAST_MODIFIED,
        DocumentsContract.Document.COLUMN_FLAGS
    };
    private final ContentResolver resolver;
    private final Uri tree;
    final String rootId;

    FolderDocuments(Context context,Uri selected){
        if(selected==null||!"content".equals(selected.getScheme())||!DocumentsContract.isTreeUri(selected))
            throw new IllegalArgumentException("Select an Android document tree");
        resolver=context.getContentResolver();tree=selected;rootId=DocumentsContract.getTreeDocumentId(selected);
        if(rootId==null||rootId.isEmpty())throw new IllegalArgumentException("Missing tree identity");
    }
    /** The restored child is addressed only through the original granted
     * parent tree and only while its exact current direct membership holds. */
    FolderDocuments(Context context,Uri selected,FolderBundle.Summary summary)throws Exception{
        if(selected==null||!"content".equals(selected.getScheme())||!DocumentsContract.isTreeUri(selected)||
            summary==null||summary.restored==null)throw new SecurityException("No live restored tree selection");
        resolver=context.getContentResolver();tree=selected;rootId=summary.restored.rootId();
        String parent=DocumentsContract.getTreeDocumentId(selected);
        FolderBundle.Node root=stat(rootId);
        if(!root.directory||!summary.root.equals(root.name)||rootId.equals(parent)||
            children(parent).stream().noneMatch(n->n.id.equals(rootId)&&n.directory&&summary.root.equals(n.name)))
            throw new SecurityException("Verified restored root changed or left its granted parent");
    }
    private Uri document(String id){return DocumentsContract.buildDocumentUriUsingTree(tree,id);}
    /** For a separately owner-selected, checked child only. Caller must
     * revalidate the exact direct membership and grant before offering it. */
    Uri checkedDocument(String parent,String id)throws Exception{
        FolderBundle.Node node=stat(id);if(node.directory||children(parent).stream().noneMatch(n->n.id.equals(id)&&n.name.equals(node.name)&&!n.directory))
            throw new SecurityException("Document left its verified authorized parent");return document(id);
    }
    private static long optionalLong(Cursor cursor,String column){
        int index=cursor.getColumnIndex(column);
        return index<0||cursor.isNull(index)?-1:cursor.getLong(index);
    }
    private static void complete(Cursor cursor)throws IOException{
        if(cursor==null)throw new IOException("Document provider unavailable");
        Bundle extras=cursor.getExtras();
        if(extras!=null&&(extras.getBoolean(DocumentsContract.EXTRA_LOADING,false)||extras.containsKey(DocumentsContract.EXTRA_ERROR)))
            throw new IOException("Document provider did not return a complete inventory");
    }
    private static FolderBundle.Node node(Cursor cursor)throws Exception{
        String id=cursor.getString(cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DOCUMENT_ID));
        String name=cursor.getString(cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DISPLAY_NAME));
        String mime=cursor.getString(cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_MIME_TYPE));
        long flags=optionalLong(cursor,DocumentsContract.Document.COLUMN_FLAGS);
        if(id==null||id.isEmpty()||name==null||mime==null||flags<0||
            (flags&DocumentsContract.Document.FLAG_VIRTUAL_DOCUMENT)!=0)
            throw new IOException("Unsupported or virtual document");
        return new FolderBundle.Node(id,name,DocumentsContract.Document.MIME_TYPE_DIR.equals(mime),
            optionalLong(cursor,DocumentsContract.Document.COLUMN_SIZE),
            optionalLong(cursor,DocumentsContract.Document.COLUMN_LAST_MODIFIED));
    }
    @Override public FolderBundle.Node stat(String id)throws Exception{
        FolderBundle.checkpoint();
        try(Cursor row=resolver.query(document(id),COLUMNS,null,null,null)){
            complete(row);
            if(!row.moveToFirst())throw new IOException("Document no longer available");
            FolderBundle.Node result=node(row);
            if(!id.equals(result.id)||row.moveToNext())throw new IOException("Document identity changed");
            return result;
        }
    }
    @Override public List<FolderBundle.Node> children(String id)throws Exception{
        FolderBundle.checkpoint();
        Uri list=DocumentsContract.buildChildDocumentsUriUsingTree(tree,id);
        try(Cursor rows=resolver.query(list,COLUMNS,null,null,null)){
            complete(rows);
            List<FolderBundle.Node> results=new ArrayList<>();
            while(rows.moveToNext()){
                FolderBundle.checkpoint();
                if(results.size()>=FolderBundle.MAX_ENTRIES)throw new IOException("Document inventory exceeds folder limit");
                results.add(node(rows));
            }
            complete(rows);
            return results;
        }
    }
    @Override public InputStream read(String id)throws Exception{
        FolderBundle.checkpoint();return resolver.openInputStream(document(id));
    }
    @Override public FolderBundle.Node create(String parent,String name,boolean directory)throws Exception{
        FolderBundle.checkpoint();
        Uri created=DocumentsContract.createDocument(resolver,document(parent),
            directory?DocumentsContract.Document.MIME_TYPE_DIR:"application/octet-stream",name);
        if(created==null||!tree.getAuthority().equals(created.getAuthority()))
            throw new IOException("Document creation not confirmed");
        String id=DocumentsContract.getDocumentId(created);
        // FolderBundle verifies that the exact new ID appears in the parent
        // listing and is not an alias of any previously existing document.
        return stat(id);
    }
    @Override public OutputStream write(String id)throws Exception{
        FolderBundle.checkpoint();return resolver.openOutputStream(document(id),"wt");
    }
    /** The received bundle is copied into private storage before validation.
     * No SAF document is created before the entire manifest and every file
     * have been validated by FolderBundle.restore.
     */
    static FolderBundle.Summary restoreSelected(Context context,Uri bundleUri,Uri destination,
        FolderBundle.Progress progress)throws Exception{
        if(bundleUri==null||!"content".equals(bundleUri.getScheme()))
            throw new IllegalArgumentException("Select the received folder bundle");
        FolderDocuments dest=new FolderDocuments(context,destination);
        File temp=File.createTempFile("folder-restore-",".zip",context.getCacheDir());
        try{
            ContentResolver resolver=context.getContentResolver();
            long declared=-1;
            try(Cursor size=resolver.query(bundleUri,new String[]{OpenableColumns.SIZE},null,null,null)){
                if(size!=null&&size.moveToFirst()&&!size.isNull(0))declared=size.getLong(0);
            }catch(IllegalArgumentException omitted){/* optional provider metadata */}
            if(declared>FolderBundle.MAX_BYTES||declared>temp.getParentFile().getUsableSpace())
                throw new IOException("Insufficient private storage for the folder bundle");
            long count=0;
            try(InputStream input=resolver.openInputStream(bundleUri);FileOutputStream output=new FileOutputStream(temp)){
                if(input==null)throw new IOException("Selected bundle unavailable");
                byte[] bytes=new byte[256*1024];
                for(int n;(n=input.read(bytes))!=-1;){
                    FolderBundle.checkpoint();if(n==0)continue;
                    count=Math.addExact(count,n);
                    if(count>FolderBundle.MAX_BYTES||(declared>=0&&count>declared))throw new IOException("Bundle extent changed");
                    output.write(bytes,0,n);
                    if(progress!=null)progress.update("reading bundle",count);
                }
                output.flush();output.getFD().sync();
            }
            if(declared>=0&&count!=declared)throw new IOException("Bundle extent changed");
            return FolderBundle.restore(temp,dest,dest.rootId,progress);
        }finally{
            // The original selected bundle and any created destination tree
            // remain untouched on failure; only private temporary bytes go.
            temp.delete();
        }
    }
}
