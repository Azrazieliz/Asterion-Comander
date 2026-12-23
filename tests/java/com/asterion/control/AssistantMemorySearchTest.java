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
        var selected=ranked.selectedHits();
        require(selected.size()==2&&selected.get(0).id.equals("specific")&&selected.get(0).excerpt.equals("database encryption"),
            "native passage selection and existing exact ranked excerpts agree");
        String fragmented="A leading fragment. Nexus reads source. A trailing fragment";
        int[] interior=ProjectSourceText.completeSentenceSpan(fragmented,false,false);
        require(interior!=null&&fragmented.substring(interior[0],interior[1]).strip().equals("Nexus reads source."),
            "only complete interior source assertions admitted");
        require(ProjectSourceText.completeSentenceSpan("no complete interior sentence",false,false)==null,
            "arbitrary partial sentence never admitted");
        int[] whole=ProjectSourceText.completeSentenceSpan("Whole original without punctuation",true,true);
        require(whole!=null&&whole[0]==0&&whole[1]=="Whole original without punctuation".length(),"whole original without punctuation is still exact");

        AssistantMemorySearch japanese=new AssistantMemorySearch("木曜に利用できる倉庫を教えて");
        japanese.add("unrelated","Logistics","資料","火曜日の貨物便の予定",200,true);
        String original="木曜は倉庫Ｂが休館。木曜は倉庫Ａを利用できます。";
        japanese.add("approved-hours","Logistics","資料",original,100,true);
        String hours=japanese.render();
        require(hours.contains("Memory ID: approved-hours")&&hours.contains(original),"Japanese matching and literal excerpt");
        require(!hours.contains("Memory ID: unrelated"),"unrelated Japanese source");
        AssistantMemorySearch rawFrench=new AssistantMemorySearch("Quels objets lit Nexus ?");
        rawFrench.add("semantic-destination","Research","Owner source","read configuration",1,true);
        require(rawFrench.selectedHits().isEmpty(),"raw surface has no lexical source match");
        AssistantMemorySearch canonical=new AssistantMemorySearch("read nexus");
        canonical.add("semantic-destination","Research","Owner source","read configuration",1,true);
        require(canonical.selectedHits().size()==1&&canonical.selectedHits().get(0).id.equals("semantic-destination"),
            "canonical native meaning can select an original source unavailable to raw lexical search");
        AssistantMemorySearch mixed=new AssistantMemorySearch("CL-19の état?");
        mixed.add("normalized","Support","receipt","ＣＬ-１９の E\u0301tat est confirmé。",100,true);
        require(mixed.render().contains("ＣＬ-１９の E\u0301tat"),"width and combining accent with exact source");
        try{
            String beyondLegacy="routine ".repeat(530000)+"saffron telescope exact final source";
            ProjectSourceText source=new ProjectSourceText("large-context.txt",beyondLegacy.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            var passages=source.passages();
            require(passages.size()>512,"removed fixed source index passage ceiling");
            require(!ProjectSourceText.scanMetadataFits(source.text.length(),64L*1024)&&
                ProjectSourceText.scanMetadataFits(source.text.length(),256L*1024*1024),
                "metadata admission follows physical heap rather than source count");
            java.util.concurrent.atomic.AtomicInteger checks=new java.util.concurrent.atomic.AtomicInteger();
            boolean stopped=false;
            try{ProjectSourceIndex.build(passages,source.text.length(),()->checks.incrementAndGet()>2);}
            catch(InterruptedException cancelled){stopped=true;}
            require(stopped,"derived index reconstruction yields on cancellation instead of committing half-built index");

            ProjectSourceIndex index=ProjectSourceIndex.decode(ProjectSourceIndex.build(passages,source.text.length()).encode(),source.text.length());
            require(index.size()==passages.size(),"complete exact derived index extent");
            var last=passages.get(passages.size()-1);
            require(index.matches(passages.size()-1,last.start,last.end),"late exact index span");
            AssistantMemorySearch exact=new AssistantMemorySearch("saffron telescope");
            require(index.mightMatch(passages.size()-1,exact),"late source candidate beyond legacy index quota");
            exact.add("large/last","Asterion","source",last.text,1,true);
            require(exact.render().contains("saffron telescope exact final source"),"actual exact late excerpt");
            java.util.ArrayList<String> parameters=new java.util.ArrayList<>();parameters.add("actual-source");
            for(int i=0;i<2300;i++)parameters.add(Integer.toString(i));
            int ordinal=0;
            for(int from=1;from<parameters.size();){
                ProjectSourceIndex.QueryBatch batch=ProjectSourceIndex.queryBatch(parameters,from);from=batch.next();
                require(batch.parameters().length<=901&&batch.parameters()[0].equals("actual-source"),"platform binding admission");
                for(int i=1;i<batch.parameters().length;i++)require(batch.parameters()[i].equals(Integer.toString(ordinal++)),"preserved exact passage order");
            }
            require(ordinal==2300,"No large source passage lost to database bind-variable limit");
        }catch(Exception invalid){throw new AssertionError(invalid);}
        System.out.println("Memory search behavior passed");
    }
}
