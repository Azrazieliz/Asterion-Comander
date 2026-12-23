package com.asterion.control;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.TreeSet;

/** Infer explicit shortest candidate flow paths only from actual directional
 * connector hypotheses. No implicit causation, missing-edge refutation or
 * interpretation of an undirected stroke as an arrow. */
final class ControlVisualDiagramPaths {
    record Path(List<Integer> nodes){Path{nodes=List.copyOf(nodes);}}
    record Analysis(List<Path> paths,int sources,int sinks,boolean cyclePresent,boolean resourceAdmitted){
        Analysis{paths=List.copyOf(paths);}
    }
    private ControlVisualDiagramPaths(){}
    static Analysis inspect(ControlVisualDiagramAnalysis.Diagram diagram){
        int count=diagram.nodes().size();
        if(count==0)return new Analysis(List.of(),0,0,false,true);
        Runtime runtime=Runtime.getRuntime();long free=runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory());
        // Account for actual retained path witnesses and graph work rather
        // than a fixed maximum number of paths. Leave any unadmitted
        // remainder explicit; never fabricate the missing graph.
        long budget=Math.max(0,free/8),used=(long)count*count*24L+(1L<<20);
        if(used>budget)return new Analysis(List.of(),0,0,false,false);
        var outgoing=new ArrayList<TreeSet<Integer>>(count+1);for(int i=0;i<=count;i++)outgoing.add(new TreeSet<>());
        int[] incoming=new int[count+1];
        for(var edge:diagram.edges())for(var arrow:edge.arrowheads()){
            int toward=arrow.towardNode();int from=toward==edge.firstNode()?edge.secondNode():edge.firstNode();
            if(toward!=edge.firstNode()&&toward!=edge.secondNode()||from<1||toward<1||from>count||toward>count||from==toward)throw new IllegalArgumentException("invalid_visual_path_direction");
            if(outgoing.get(from).add(toward))incoming[toward]++;
        }
        var starts=new ArrayList<Integer>();var sinks=new ArrayList<Integer>();
        for(int i=1;i<=count;i++){
            if(incoming[i]==0&&!outgoing.get(i).isEmpty())starts.add(i);
            if(incoming[i]>0&&outgoing.get(i).isEmpty())sinks.add(i);
        }
        // Kahn's algorithm identifies actual directed cycle candidates.
        int[] degree=incoming.clone();var queue=new ArrayDeque<Integer>();for(int i=1;i<=count;i++)if(degree[i]==0)queue.add(i);
        int processed=0;while(!queue.isEmpty()){int from=queue.removeFirst();processed++;for(int toward:outgoing.get(from))if(--degree[toward]==0)queue.addLast(toward);}
        var paths=new ArrayList<Path>();
        for(int source:starts){
            int[] prior=new int[count+1];Arrays.fill(prior,-1);prior[source]=0;queue.add(source);
            while(!queue.isEmpty()){int from=queue.removeFirst();for(int toward:outgoing.get(from))if(prior[toward]<0){prior[toward]=from;queue.addLast(toward);}}
            for(int sink:sinks){if(prior[sink]<0)continue;var witness=new ArrayList<Integer>();int at=sink;while(at!=0){witness.add(at);at=prior[at];}
                if(witness.size()<3)continue;java.util.Collections.reverse(witness);
                long next=used+witness.size()*160L+512L;if(next>budget)return new Analysis(paths,starts.size(),sinks.size(),processed!=count,false);
                used=next;paths.add(new Path(witness));}
        }
        return new Analysis(paths,starts.size(),sinks.size(),processed!=count,true);
    }
}
