package com.asterion.control;

import java.math.BigInteger;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.PriorityQueue;
import java.util.TreeSet;

/**
 * Deterministic, bounded computation. Inputs are inert typed data, never code.
 * The model can formulate problems; the engine solves them and checks witnesses.
 * No network, Android permissions, native weights or external dependencies.
 */
final class AssistantCompute {
    static final String FENCE="asterion_compute";
    static final String GUIDANCE="For exact linear systems, dependency scheduling or nonnegative shortest paths, "+
        "request one complete fenced asterion_compute block. Linear: first line linear|x|y (variable names), "+
        "then rows eq|a|b|c meaning a*x+b*y=c; coefficients integers, decimals or fractions. "+
        "Schedule: first line schedule, then task|id|integer duration|comma-separated prerequisite IDs (empty if none). "+
        "Assumes unlimited parallel workers, all durations in the same unit. "+
        "Shortest path: first line path|start|end, then edge|from|to|nonnegative integer weight (directed edges). "+
        "Only use given or explicitly assumed inputs; the exact local result is returned by the solver. "+
        "Do not invent a solution or mix calculation and compute requests. "+
        "Do not imply a schedule was executed or a real-world route was checked.";
    static final int LIMIT=12000;
    private static final String CLOSE=String.valueOf((char)96).repeat(3);
    private static final String OPEN=CLOSE+FENCE;

    private AssistantCompute(){}

    static final class Receipt {
        final String operation, input, result, error;
        Receipt(String operation,String input,String result,String error){
            this.operation=operation;this.input=input;this.result=result;this.error=error;
        }
        boolean ok(){return error.isEmpty();}
        String reference(){
            if(!ok())throw new IllegalStateException("compute_request_failed");
            return "Verified local "+operation+" computation (mathematical result for exactly these inputs; "+
                "not proof that the inputs reflect the user's intent):\n"+input+"\nResult:\n"+result+
                "\nUse these results exactly. No more local tool execution is authorized in this reasoning pass.";
        }
        String render(){
            return ok()?"\n\n**Verified local "+operation+" result**\n\nInputs:\n"+CLOSE+"text\n"+input+"\n"+CLOSE+
                "\n\n"+result:"\n\nLocal computation rejected: "+error+". No solution was certified.";
        }
    }

    /** Explicit standalone owner input can use the engine even without model weights. */
    static boolean explicit(String text){
        if(text==null)return false;
        String s=text.stripLeading();
        return s.startsWith(OPEN+"\n")||s.startsWith(OPEN+"\r\n")||s.equals(OPEN);
    }
    static Receipt direct(String text){
        if(!explicit(text))return null;
        String s=text.strip().replace("\r\n","\n");
        if(s.length()<OPEN.length()+CLOSE.length()+2||
                s.length()>LIMIT+OPEN.length()+CLOSE.length()+2||
                !s.endsWith("\n"+CLOSE))return failed("invalid or incomplete computation block");
        String body=s.substring(OPEN.length()+1,s.length()-CLOSE.length()-1);
        if(body.contains(CLOSE))return failed("exactly one computation block is required");
        return solve(body);
    }
    static Receipt evaluate(String response){
        String body=AssistantStructured.singleBlock(response,FENCE);
        return body==null?null:solve(body);
    }
    private static Receipt failed(String message){return new Receipt("compute","","",message);}
    private static Receipt solve(String body){
        try{
            if(body==null||body.length()>LIMIT)throw new IllegalArgumentException("input exceeds computation limit");
            String[] lines=body.strip().split("\\R",-1);
            if(lines.length<2||lines.length>513)throw new IllegalArgumentException("invalid row count");
            String[] header=fields(lines[0]);
            String result;
            switch(header[0]){
                case "linear":result=linear(header,lines);break;
                case "schedule":result=schedule(header,lines);break;
                case "path":result=path(header,lines);break;
                default:throw new IllegalArgumentException("unsupported computation");
            }
            return new Receipt(header[0],body.strip(),result,"");
        }catch(IllegalArgumentException|ArithmeticException invalid){
            return failed(invalid.getMessage()==null?"invalid numeric input":invalid.getMessage());
        }
    }
    private static String[] fields(String line){
        String[] parts=line.split("\\|",-1);
        for(int i=0;i<parts.length;i++)parts[i]=parts[i].strip();
        return parts;
    }
    private static String id(String name){
        if(!name.matches("[A-Za-z][A-Za-z0-9_]{0,31}"))throw new IllegalArgumentException("invalid identifier");
        return name;
    }
    private static long weight(String s){
        if(!s.matches("[0-9]{1,9}"))throw new IllegalArgumentException("invalid nonnegative integer");
        return Long.parseLong(s);
    }

    // Exact reduced fractions with explicit intermediate magnitude budget.
    private static final class Q {
        final BigInteger n,d;
        static final Q ZERO=new Q(BigInteger.ZERO,BigInteger.ONE), ONE=new Q(BigInteger.ONE,BigInteger.ONE);
        Q(BigInteger n,BigInteger d){
            if(d.signum()==0)throw new ArithmeticException("zero denominator");
            if(d.signum()<0){n=n.negate();d=d.negate();}
            BigInteger g=n.gcd(d);this.n=n.divide(g);this.d=d.divide(g);
            if(this.n.bitLength()>4096||this.d.bitLength()>4096)
                throw new ArithmeticException("exact arithmetic magnitude limit");
        }
        static Q parse(String s){
            if(s.matches("-?[0-9]{1,12}/[0-9]{1,12}")){
                String[] p=s.split("/");return new Q(new BigInteger(p[0]),new BigInteger(p[1]));
            }
            if(!s.matches("-?[0-9]{1,12}(\\.[0-9]{1,12})?"))
                throw new IllegalArgumentException("invalid coefficient");
            java.math.BigDecimal v=new java.math.BigDecimal(s);
            return new Q(v.unscaledValue(),BigInteger.TEN.pow(v.scale()));
        }
        boolean zero(){return n.signum()==0;}
        Q add(Q b){return new Q(n.multiply(b.d).add(b.n.multiply(d)),d.multiply(b.d));}
        Q subtract(Q b){return new Q(n.multiply(b.d).subtract(b.n.multiply(d)),d.multiply(b.d));}
        Q multiply(Q b){return new Q(n.multiply(b.n),d.multiply(b.d));}
        Q divide(Q b){return new Q(n.multiply(b.d),d.multiply(b.n));}
        Q negate(){return new Q(n.negate(),d);}
        public String toString(){return d.equals(BigInteger.ONE)?n.toString():n+"/"+d;}
    }
    private static String vector(String[] names,Q[] x){
        StringBuilder out=new StringBuilder();
        for(int i=0;i<x.length;i++){
            if(i>0)out.append(", ");out.append(names[i]).append(" = ").append(x[i]);
        }
        return out.toString();
    }
    private static Q[] zeros(int n){Q[] x=new Q[n];Arrays.fill(x,Q.ZERO);return x;}
    private static void verify(Q[][] original,Q[] x,boolean homogeneous){
        for(Q[] row:original){
            Q sum=Q.ZERO;
            for(int j=0;j<x.length;j++)sum=sum.add(row[j].multiply(x[j]));
            if(!sum.subtract(homogeneous?Q.ZERO:row[x.length]).zero())
                throw new IllegalStateException("linear_solution_witness_invalid");
        }
    }
    private static String linear(String[] header,String[] lines){
        int n=header.length-1,m=lines.length-1;
        if(n<1||n>12||m<1||m>16)throw new IllegalArgumentException("linear system size limit");
        String[] names=Arrays.copyOfRange(header,1,header.length);
        HashSet<String> seen=new HashSet<>();
        for(String name:names)if(!seen.add(id(name)))throw new IllegalArgumentException("duplicate variable");
        Q[][] original=new Q[m][n+1],a=new Q[m][n+1];
        // Track the row combinations, so an inconsistent result has an
        // independently checked certificate 0 = nonzero as well.
        Q[][] transform=new Q[m][m];
        for(int i=0;i<m;i++){
            String[] row=fields(lines[i+1]);
            if(row.length!=n+2||!row[0].equals("eq"))throw new IllegalArgumentException("invalid equation row");
            for(int j=0;j<=n;j++)a[i][j]=original[i][j]=Q.parse(row[j+1]);
            Arrays.fill(transform[i],Q.ZERO);transform[i][i]=Q.ONE;
        }
        int[] pivot=new int[n];Arrays.fill(pivot,-1);int rank=0;
        for(int col=0;col<n&&rank<m;col++){
            int p=rank;while(p<m&&a[p][col].zero())p++;
            if(p==m)continue;
            Q[] swap=a[p];a[p]=a[rank];a[rank]=swap;
            swap=transform[p];transform[p]=transform[rank];transform[rank]=swap;
            Q scale=a[rank][col];
            for(int j=0;j<=n;j++)a[rank][j]=a[rank][j].divide(scale);
            for(int j=0;j<m;j++)transform[rank][j]=transform[rank][j].divide(scale);
            for(int i=0;i<m;i++)if(i!=rank&&!a[i][col].zero()){
                Q factor=a[i][col];
                for(int j=0;j<=n;j++)a[i][j]=a[i][j].subtract(factor.multiply(a[rank][j]));
                for(int j=0;j<m;j++)transform[i][j]=transform[i][j].subtract(factor.multiply(transform[rank][j]));
            }
            pivot[col]=rank++;
        }
        for(int i=0;i<m;i++){
            boolean allZero=true;
            for(int j=0;j<n;j++)if(!a[i][j].zero())allZero=false;
            if(allZero&&!a[i][n].zero()){
                for(int j=0;j<=n;j++){
                    Q sum=Q.ZERO;
                    for(int k=0;k<m;k++)sum=sum.add(transform[i][k].multiply(original[k][j]));
                    if(!sum.subtract(a[i][j]).zero())throw new IllegalStateException("linear_inconsistency_witness_invalid");
                }
                return "No solution (inconsistent system). Verified row combination gives 0 = "+a[i][n]+
                    ".\nEquation multipliers: "+Arrays.toString(transform[i]);
            }
        }
        Q[] particular=zeros(n);
        for(int j=0;j<n;j++)if(pivot[j]>=0)particular[j]=a[pivot[j]][n];
        verify(original,particular,false);
        if(rank==n)return "Unique exact solution: "+vector(names,particular)+".\nChecked against all "+m+" original equations.";
        StringBuilder out=new StringBuilder("Infinitely many solutions. Particular solution: ").append(vector(names,particular))
            .append(".\nGeneral solution = particular solution plus arbitrary multiples of these independent directions:");
        for(int free=0;free<n;free++)if(pivot[free]<0){
            Q[] direction=zeros(n);direction[free]=Q.ONE;
            for(int j=0;j<n;j++)if(pivot[j]>=0)direction[j]=a[pivot[j]][free].negate();
            verify(original,direction,true);
            out.append("\n- Free variable ").append(names[free]).append(": ").append(vector(names,direction));
        }
        return out.append("\nAll solution witnesses checked against the original equations.").toString();
    }

    private static final class Task {
        final String name;final long duration;final TreeSet<String> deps=new TreeSet<>(),next=new TreeSet<>();
        long earliest,latest;int indegree;
        Task(String name,long duration){this.name=name;this.duration=duration;}
    }
    private static String schedule(String[] header,String[] lines){
        if(header.length!=1||lines.length>65)throw new IllegalArgumentException("schedule size limit");
        Map<String,Task> tasks=new LinkedHashMap<>();
        int edges=0;
        for(int i=1;i<lines.length;i++){
            String[] row=fields(lines[i]);
            if(row.length!=4||!row[0].equals("task"))throw new IllegalArgumentException("invalid task row");
            Task t=new Task(id(row[1]),weight(row[2]));
            if(tasks.putIfAbsent(t.name,t)!=null)throw new IllegalArgumentException("duplicate task");
            if(!row[3].isEmpty())for(String dep:row[3].split(",",-1)){
                if(!t.deps.add(id(dep.strip()))||++edges>512)throw new IllegalArgumentException("duplicate or excessive dependency");
            }
        }
        PriorityQueue<String> ready=new PriorityQueue<>();
        for(Task t:tasks.values()){
            for(String dep:t.deps){
                Task p=tasks.get(dep);
                if(p==null)throw new IllegalArgumentException("unknown prerequisite");
                p.next.add(t.name);
            }
            t.indegree=t.deps.size();if(t.indegree==0)ready.add(t.name);
        }
        ArrayList<Task> ordered=new ArrayList<>();long makespan=0;
        while(!ready.isEmpty()){
            Task t=tasks.get(ready.remove());ordered.add(t);
            long finish=t.earliest+t.duration;makespan=Math.max(makespan,finish);
            for(String name:t.next){
                Task child=tasks.get(name);child.earliest=Math.max(child.earliest,finish);
                if(--child.indegree==0)ready.add(name);
            }
        }
        if(ordered.size()!=tasks.size()){
            // A Kahn residual contains a directed cycle; extract a concrete
            // witness by following a residual prerequisite until repetition.
            Task cursor=tasks.values().stream().filter(t->t.indegree>0).findFirst().orElseThrow();
            List<String> chain=new ArrayList<>();
            while(!chain.contains(cursor.name)){
                chain.add(cursor.name);
                cursor=cursor.deps.stream().map(tasks::get).filter(t->t.indegree>0).findFirst().orElseThrow();
            }
            int begin=chain.indexOf(cursor.name);
            List<String> cycle=new ArrayList<>(chain.subList(begin,chain.size()));
            cycle.add(cursor.name);
            java.util.Collections.reverse(cycle);
            return "No feasible dependency schedule: cycle "+String.join(" -> ",cycle)+".";
        }
        for(int i=ordered.size()-1;i>=0;i--){
            Task t=ordered.get(i);long latestFinish=makespan;
            for(String child:t.next)latestFinish=Math.min(latestFinish,tasks.get(child).latest);
            t.latest=latestFinish-t.duration;
        }
        StringBuilder out=new StringBuilder("Minimum completion time: ").append(makespan)
            .append(" time units (unlimited parallel workers; no additional resource constraints).\n\n")
            .append("Task | Earliest start | Earliest finish | Latest start | Slack\n")
            .append("--- | ---: | ---: | ---: | ---:");
        TreeSet<String> critical=new TreeSet<>();
        for(Task t:ordered){
            if(t.earliest<0||t.latest<t.earliest||t.earliest+t.duration>makespan)
                throw new IllegalStateException("schedule_witness_invalid");
            for(String dep:t.deps)if(tasks.get(dep).earliest+tasks.get(dep).duration>t.earliest||
                    tasks.get(dep).latest+tasks.get(dep).duration>t.latest)
                throw new IllegalStateException("schedule_dependency_invalid");
            long slack=t.latest-t.earliest;if(slack==0)critical.add(t.name);
            out.append("\n").append(t.name).append(" | ").append(t.earliest).append(" | ")
                .append(t.earliest+t.duration).append(" | ").append(t.latest).append(" | ").append(slack);
        }
        return out.append("\n\nCritical tasks (zero slack): ").append(String.join(", ",critical))
            .append(". Dependency feasibility checked; no task has been executed.").toString();
    }

    private static final class Edge {
        final String from,to;final long cost;
        Edge(String from,String to,long cost){this.from=from;this.to=to;this.cost=cost;}
    }
    private static String path(String[] header,String[] lines){
        if(header.length!=3)throw new IllegalArgumentException("invalid path endpoints");
        String start=id(header[1]),end=id(header[2]);
        Map<String,List<Edge>> graph=new LinkedHashMap<>();
        List<Edge> edges=new ArrayList<>();
        HashSet<String> unique=new HashSet<>();
        graph.put(start,new ArrayList<>());graph.putIfAbsent(end,new ArrayList<>());
        for(int i=1;i<lines.length;i++){
            String[] row=fields(lines[i]);
            if(row.length!=4||!row[0].equals("edge"))throw new IllegalArgumentException("invalid edge row");
            Edge e=new Edge(id(row[1]),id(row[2]),weight(row[3]));
            if(!unique.add(e.from+"|"+e.to))throw new IllegalArgumentException("duplicate directed edge");
            graph.computeIfAbsent(e.from,k->new ArrayList<>()).add(e);
            graph.computeIfAbsent(e.to,k->new ArrayList<>());
            edges.add(e);
        }
        if(graph.size()>128||edges.size()>512)throw new IllegalArgumentException("graph size limit");
        final long inf=Long.MAX_VALUE/4;
        Map<String,Long> distance=new LinkedHashMap<>();
        Map<String,Edge> previous=new LinkedHashMap<>();
        TreeSet<String> remaining=new TreeSet<>(graph.keySet());
        for(String node:graph.keySet())distance.put(node,inf);
        distance.put(start,0L);
        // Bounded O(V^2 + E) Dijkstra: avoids mutable-priority comparator traps.
        while(!remaining.isEmpty()){
            String node=null;long best=inf;
            for(String candidate:remaining)if(distance.get(candidate)<best){
                best=distance.get(candidate);node=candidate;
            }
            if(node==null)break;
            remaining.remove(node);
            for(Edge e:graph.get(node)){
                long d=best+e.cost;
                if(d<distance.get(e.to)){
                    if(!remaining.contains(e.to))throw new IllegalStateException("path_finalized_vertex_changed");
                    distance.put(e.to,d);previous.put(e.to,e);
                }
            }
        }
        // Feasible distance labels certify no path can be cheaper.
        for(Edge e:edges)if(distance.get(e.from)!=inf&&distance.get(e.to)>distance.get(e.from)+e.cost)
            throw new IllegalStateException("shortest_path_lower_bound_invalid");
        long best=distance.get(end);
        if(best==inf)return "No directed path exists from "+start+" to "+end+" in the supplied graph.";
        List<String> route=new ArrayList<>();String cursor=end;long sum=0;
        while(!cursor.equals(start)){
            if(route.size()>=graph.size())throw new IllegalStateException("shortest_path_witness_cycle");
            route.add(cursor);Edge e=previous.get(cursor);
            if(e==null||!e.to.equals(cursor))throw new IllegalStateException("shortest_path_witness_missing");
            sum+=e.cost;cursor=e.from;
        }
        route.add(start);java.util.Collections.reverse(route);
        if(sum!=best)throw new IllegalStateException("shortest_path_witness_cost_invalid");
        return "Shortest directed path: "+String.join(" -> ",route)+".\nTotal cost: "+best+
            ".\nPath cost and optimality inequalities checked for the supplied graph.";
    }
}
