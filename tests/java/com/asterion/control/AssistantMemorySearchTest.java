package com.asterion.control;
public final class AssistantMemorySearchTest {
    private static void require(boolean value,String name){if(!value)throw new AssertionError(name);}
    public static void main(String[] args){
        AssistantMemorySearch s=new AssistantMemorySearch("Find the rare orchid configuration");
        for(int i=0;i<4095;i++)s.add("recent-"+i,"General","note","routine information "+i,100+i,false);
        s.add("old","Asterion","owner decision","rare orchid configuration",1,true);
        require(s.render().contains("Memory ID: old"),"old match");
        AssistantMemorySearch longText=new AssistantMemorySearch("saffron telescope");
        String prefix="irrelevant ".repeat(600);
        String content=prefix+"saffron telescope 🌱 source passage";
        longText.add("long","Asterion","spec",content,1,true);
        String result=longText.render();
        require(result.contains("Exact excerpt UTF-16"),"excerpt label");
        require(result.contains("saffron telescope"),"late passage");
        require(result.contains("Memory ID: long"),"source id");
        require(result.length()<=4500,"bounded output");
        AssistantMemorySearch noTerms=new AssistantMemorySearch("the and please");
        require(noTerms.empty(),"stop words");
        AssistantMemorySearch named=new AssistantMemorySearch("Can you tell me about Bella Alice?");
        named.add("old-document","General","NoWorld atlas",
            "The atlas can tell me about version and manifestation. This is a document explanation.",100,true);
        require(named.render().isEmpty(),"unrelated document does not match request preamble");
        named.add("subject","General","Research","Bella Alice is a subject of this record.",1,true);
        require(named.render().contains("Memory ID: subject"),"actual subject retained");
        require(!named.render().contains("Memory ID: old-document"),"unrelated atlas excluded");
        AssistantMemorySearch ranked=new AssistantMemorySearch("database encryption");
        ranked.add("recent","General","note","database",100,false);
        ranked.add("specific","Project","note","database encryption",1,true);
        require(ranked.render().indexOf("specific")<ranked.render().indexOf("recent"),"relevance before recency");
        AssistantMemorySearch japanese=new AssistantMemorySearch("木曜に利用できる倉庫を教えて");
        japanese.add("unrelated","Logistics","資料","火曜日の貨物便の予定",200,true);
        String original="木曜は倉庫Ｂが休館。木曜は倉庫Ａを利用できます。";
        japanese.add("approved-hours","Logistics","資料",original,100,true);
        String hours=japanese.render();
        require(hours.contains("Memory ID: approved-hours")&&hours.contains(original),"Japanese matching and literal excerpt");
        require(!hours.contains("Memory ID: unrelated"),"unrelated Japanese source");
        AssistantMemorySearch mixed=new AssistantMemorySearch("CL-19の état?");
        mixed.add("normalized","Support","receipt","ＣＬ-１９の E\u0301tat est confirmé。",100,true);
        require(mixed.render().contains("ＣＬ-１９の E\u0301tat"),"width and combining accent with exact source");
        System.out.println("Memory search behavior passed");
    }
}
