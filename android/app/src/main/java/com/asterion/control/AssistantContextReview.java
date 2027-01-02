package com.asterion.control;

import java.util.ArrayList;
import java.util.List;

/** One ordinary Chat context review. Category changes only change the visible
 * row index, never selections in another category. A withdrawn exact prior
 * ref may be kept or explicitly removed, but cannot be newly selected. */
final class AssistantContextReview {
    enum Kind {DOCUMENT,REPOSITORY,WORK,CAPTURE,MODEL,DEFAULT_MODEL,NOTE}
    record Choice(Kind kind,String label,Object identity,boolean selected,boolean available){}
    record Selection(AssistantProjectSelection context,AssistantProjectSelection.WorkRef model){}
    private final List<Choice> choices;
    private final boolean[] checked;
    AssistantContextReview(List<Choice> choices){
        this.choices=List.copyOf(choices);checked=new boolean[choices.size()];
        for(int i=0;i<checked.length;i++)checked[i]=choices.get(i).selected();
    }
    Choice row(int index){return choices.get(index);}
    boolean checked(int index){return checked[index];}
    static boolean model(Kind kind){return kind==Kind.MODEL||kind==Kind.DEFAULT_MODEL;}
    List<Integer> visible(Kind filter){
        ArrayList<Integer> indices=new ArrayList<>();
        for(int i=0;i<choices.size();i++){Kind kind=choices.get(i).kind();if(filter==null||kind==filter||filter==Kind.MODEL&&kind==Kind.DEFAULT_MODEL)indices.add(i);}
        return indices;
    }
    void toggle(int index){
        Choice choice=choices.get(index);
        if(model(choice.kind())){
            if(!choice.available())return;
            for(int i=0;i<checked.length;i++)if(model(choices.get(i).kind()))checked[i]=i==index;
        }else if(choice.identity()!=null&&(choice.available()||checked[index]))checked[index]=!checked[index];
    }
    int sourcesSelected(){int total=0;for(int i=0;i<checked.length;i++)if(checked[i]&&choices.get(i).identity()!=null&&!model(choices.get(i).kind()))total++;return total;}
    static boolean sameContext(AssistantProjectSelection a,AssistantProjectSelection b){
        if(a==b)return true;if(a==null||b==null||!a.project.equals(b.project))return false;
        return new java.util.HashSet<>(a.refs).equals(new java.util.HashSet<>(b.refs))&&new java.util.HashSet<>(a.repositories).equals(new java.util.HashSet<>(b.repositories))&&
            new java.util.HashSet<>(a.work).equals(new java.util.HashSet<>(b.work))&&new java.util.HashSet<>(a.captures).equals(new java.util.HashSet<>(b.captures));
    }
    Selection selection(String project){
        ArrayList<AssistantProjectSelection.Ref> docs=new ArrayList<>(),captures=new ArrayList<>();
        ArrayList<AssistantProjectSelection.RepositoryRef> repos=new ArrayList<>();ArrayList<AssistantProjectSelection.WorkRef> results=new ArrayList<>();
        AssistantProjectSelection.WorkRef model=null;boolean modelChosen=false;
        for(int i=0;i<checked.length;i++){
            Choice choice=choices.get(i);if(!checked[i])continue;
            switch(choice.kind()){
                case DOCUMENT->docs.add((AssistantProjectSelection.Ref)choice.identity());
                case REPOSITORY->repos.add((AssistantProjectSelection.RepositoryRef)choice.identity());
                case WORK->results.add((AssistantProjectSelection.WorkRef)choice.identity());
                case CAPTURE->captures.add((AssistantProjectSelection.Ref)choice.identity());
                case MODEL->{if(modelChosen)throw new IllegalArgumentException("multiple_reviewed_native_models");model=(AssistantProjectSelection.WorkRef)choice.identity();modelChosen=true;}
                case DEFAULT_MODEL->{if(modelChosen)throw new IllegalArgumentException("multiple_reviewed_native_models");modelChosen=true;}
                case NOTE->{}
            }
        }
        if(!modelChosen)throw new IllegalArgumentException("reviewed_model_choice_required");
        if(model!=null){
            AssistantProjectSelection.WorkRef exact=model;
            for(var ref:results)if(ref.taskId().equals(exact.taskId())&&!ref.resultDigest().equals(exact.resultDigest()))throw new SecurityException("selected_model_result_changed");
            results.removeIf(ref->ref.taskId().equals(exact.taskId()));results.add(exact);
        }
        AssistantProjectSelection context=docs.isEmpty()&&repos.isEmpty()&&results.isEmpty()&&captures.isEmpty()?null:new AssistantProjectSelection(project,docs,repos,results,captures);
        return new Selection(context,model);
    }
}
