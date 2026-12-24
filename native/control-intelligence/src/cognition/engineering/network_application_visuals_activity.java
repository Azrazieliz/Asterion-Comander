    private static String pointer(String key){return key.replace("~","~0").replace("/","~1");}
    private void output(LinearLayout parent,Object value,String key){outputAt(parent,value,key,"");}
    private void outputAt(LinearLayout parent,Object value,String key,String path){
        if(NativeResultViews.render(this,parent,value,plan,path))return;
        if(value instanceof Map<?,?> m){
            for(var e:m.entrySet()){
                Object child=e.getValue();String name=String.valueOf(e.getKey());String next=path+"/"+pointer(name);
                if(child instanceof Map<?,?>||child instanceof List<?>){parent.addView(heading(label(name),17));outputAt(parent,child,"",next);}
                else outputAt(parent,child,label(name),next);
            }
        }else if(value instanceof List<?> l){
            if(l.isEmpty())parent.addView(text("No entries",14,MUTED));
            for(int i=0;i<l.size();i++){LinearLayout row=card(parent);row.addView(heading("Result "+(i+1),15));outputAt(row,l.get(i),"",path+"/"+i);}
        }else parent.addView(text((key.isEmpty()?"":key+": ")+String.valueOf(value),16,INK));
    }
