package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public final class RepositoryFolderIntakeTest {
    private static void check(boolean passed,String why){if(!passed)throw new AssertionError(why);}
    private static final class Tree implements FolderBundle.Tree {
        final Map<String,FolderBundle.Node> nodes=new HashMap<>();
        final Map<String,List<String>> children=new HashMap<>();
        final Map<String,byte[]> data=new HashMap<>();
        int reads;
        void folder(String id,String name,String... child){nodes.put(id,new FolderBundle.Node(id,name,true,0,1));children.put(id,List.of(child));}
        void file(String id,String name,String value){byte[] bytes=value.getBytes(StandardCharsets.UTF_8);nodes.put(id,new FolderBundle.Node(id,name,false,bytes.length,1));data.put(id,bytes);}
        public FolderBundle.Node stat(String id){return nodes.get(id);}
        public List<FolderBundle.Node> children(String id){
            if(id.equals("git"))throw new AssertionError("Excluded metadata was traversed");
            return children.get(id).stream().map(nodes::get).toList();
        }
        public InputStream read(String id){reads++;if(id.equals("secret"))throw new AssertionError("Credential contents read");return new ByteArrayInputStream(data.get(id));}
    }
    public static void main(String[] args)throws Exception{
        Tree tree=new Tree();tree.folder("root","project","pkg","git","secret","bin");
        tree.folder("pkg","pkg","marker","code");tree.folder("git",".git");
        tree.file("marker","__init__.py","");tree.file("code","engine.py","def café():\n    return 'λ'\n");
        tree.file("secret",".env","DO_NOT_READ");tree.file("bin","image.png","not source");
        var inventory=RepositoryFolderIntake.inventory(tree,"root",()->true);
        check(inventory.files().size()==2&&inventory.omissions().size()==3&&tree.reads==0,"Inventory omitted or read unexpected sources");
        var initialized=inventory.files().get(0);var code=inventory.files().get(1);
        check(initialized.path().equals("pkg/__init__.py")&&code.path().equals("pkg/engine.py"),"Original relative paths changed");
        check(RepositoryFolderIntake.module(initialized.path(),".").equals("pkg")&&RepositoryFolderIntake.module(code.path(),".").equals("pkg.engine"),"Owner-confirmed import root did not preserve package identity");
        var empty=RepositoryFolderIntake.read(tree,initialized,()->true);
        check(empty.text().isEmpty()&&empty.sha256().equals("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),"An exact empty package marker was lost");
        check(RepositoryFolderIntake.read(tree,code,()->true).text().equals("def café():\n    return 'λ'\n"),"Original UTF-8 bytes changed");
        check(inventory.same(RepositoryFolderIntake.inventory(tree,"root",()->true)),"Unchanged source manifest differs");
        tree.nodes.put("code",new FolderBundle.Node("code","engine.py",false,tree.data.get("code").length,2));
        boolean refused=false;try{RepositoryFolderIntake.read(tree,code,()->true);}catch(java.io.IOException expected){refused=true;}
        check(refused&&!inventory.same(RepositoryFolderIntake.inventory(tree,"root",()->true)),"A changed file was silently accepted");
        System.out.println("Repository folder intake: seven exact inventory and read checks passed.");
    }
}
