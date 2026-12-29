package __GENERATED_PACKAGE__;

import android.graphics.Typeface;
import android.text.*;
import android.view.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Actual source collection browser. Search inspects original values rather
 * than invented display labels; sorted/filter indexes preserve canonical
 * selected row and committed revision. */
final class SourceCollectionView {
    private final MainActivity host;
    SourceCollectionView(MainActivity host){this.host=host;}
    private record Row(int index,Object value){}
    void render(JSONObject view)throws Exception{
        Object value=host.projection(view);if(!(value instanceof List<?> original)){host.note(host.summarize(value));return;}
        String id=view.getString("id"),detail=view.getString("rowDetailRoute"),pin=host.statePin;
        JSONArray fields=view.optJSONArray("recordColumns");List<String> paths=new ArrayList<>(),labels=new ArrayList<>();
        if(fields!=null)for(int i=0;i<fields.length();i++){JSONObject f=fields.getJSONObject(i);paths.add(f.getString("path"));labels.add(f.getString("title"));}
        EditText search=new EditText(host);search.setSingleLine(true);search.setHint("Search "+view.getString("title"));search.setContentDescription("Search original collection");host.body.addView(search);
        LinearLayout controls=new LinearLayout(host);Spinner sort=new Spinner(host);List<String> choices=new ArrayList<>();choices.add("Original order");choices.addAll(labels);sort.setAdapter(new ArrayAdapter<>(host,android.R.layout.simple_spinner_dropdown_item,choices));controls.addView(sort,new LinearLayout.LayoutParams(0,-2,1));CheckBox desc=new CheckBox(host);desc.setText("Descending");controls.addView(desc);host.body.addView(controls);
        int visibleColumns=Math.min(paths.size(),Math.max(1,(host.getResources().getConfiguration().screenWidthDp-100)/100));if(visibleColumns<paths.size())host.note("Open a record to inspect all "+paths.size()+" original fields.");
        LinearLayout panel=host.editors.column();host.body.addView(panel);int pageSize=host.getResources().getConfiguration().screenHeightDp>=800?30:15;int[] page={0};
        Runnable draw=()->{try{
            panel.removeAllViews();String query=search.getText().toString().trim().toLowerCase(Locale.ROOT);ArrayList<Row> rows=new ArrayList<>();
            for(int i=0;i<original.size();i++){Object item=original.get(i);if(query.isEmpty()||AppModel.encode(item).toLowerCase(Locale.ROOT).contains(query))rows.add(new Row(i,item));}
            int choice=sort.getSelectedItemPosition();if(choice>0&&choice<=paths.size()){String field=paths.get(choice-1);Comparator<Row> order=(a,b)->compare(AppModel.get(a.value(),field),AppModel.get(b.value(),field));if(desc.isChecked())order=order.reversed();rows.sort(order.thenComparingInt(Row::index));}else if(desc.isChecked())Collections.reverse(rows);
            int pages=Math.max(1,(rows.size()+pageSize-1)/pageSize);page[0]=Math.max(0,Math.min(page[0],pages-1));TextView count=new TextView(host);count.setText(rows.size()+" of "+original.size()+" · "+(page[0]+1)+"/"+pages);panel.addView(count);
            if(!labels.isEmpty()){LinearLayout header=new LinearLayout(host);for(String label:labels.subList(0,visibleColumns)){TextView text=new TextView(host);text.setTypeface(null,Typeface.BOLD);text.setText(label);header.addView(text,new LinearLayout.LayoutParams(0,-2,1));}panel.addView(header);}
            for(int i=page[0]*pageSize;i<Math.min(rows.size(),(page[0]+1)*pageSize);i++){Row row=rows.get(i);LinearLayout item=new LinearLayout(host);item.setPadding(0,host.editors.dp(5),0,host.editors.dp(5));if(paths.isEmpty()){TextView cell=new TextView(host);cell.setText(host.summarize(row.value()));item.addView(cell,new LinearLayout.LayoutParams(0,-2,1));}else for(String path:paths.subList(0,visibleColumns)){TextView cell=new TextView(host);cell.setText(host.summarize(AppModel.get(row.value(),path)));item.addView(cell,new LinearLayout.LayoutParams(0,-2,1));}
                Button inspect=host.editors.button("Open",()->{if(!Objects.equals(pin,host.statePin)){host.status.setText("Original record selection expired");return;}host.selections.put(id,new MainActivity.Selection(pin,row.value()));host.navigate(detail);});inspect.setContentDescription("Inspect original item "+(row.index()+1));item.addView(inspect);panel.addView(item);}
            LinearLayout nav=new LinearLayout(host);if(page[0]>0)nav.addView(host.editors.button("Previous",()->{page[0]--;drawLater(panel); }));if(page[0]+1<pages)nav.addView(host.editors.button("Next",()->{page[0]++;drawLater(panel); }));panel.addView(nav);
        }catch(Exception e){host.status.setText(host.message(e));}};
        panel.setTag(draw);search.addTextChangedListener(new TextWatcher(){public void beforeTextChanged(CharSequence s,int start,int count,int after){}public void onTextChanged(CharSequence s,int start,int before,int count){page[0]=0;draw.run();}public void afterTextChanged(Editable e){}});
        sort.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){public void onItemSelected(AdapterView<?> p,View v,int x,long key){page[0]=0;draw.run();}public void onNothingSelected(AdapterView<?> p){}});desc.setOnCheckedChangeListener((b,x)->{page[0]=0;draw.run();});
        draw.run();host.related(view);
    }
    private static void drawLater(LinearLayout panel){Object tag=panel.getTag();if(tag instanceof Runnable r)r.run();}
    private static int compare(Object a,Object b){if(a==AppModel.MISSING)return b==AppModel.MISSING?0:1;if(b==AppModel.MISSING)return -1;if(a==null)return b==null?0:1;if(b==null)return -1;if(a instanceof Number&&b instanceof Number){try{return new java.math.BigDecimal(a.toString()).compareTo(new java.math.BigDecimal(b.toString()));}catch(NumberFormatException ignored){}}return String.valueOf(a).compareToIgnoreCase(String.valueOf(b));}
}
