package com.asterion.control;

import java.util.*;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Develop an empirical relation from attributed measurements, optionally on
 * a pinned source investigation. Host performs experimental design and
 * coordinate least squares. The executable is the existing native numerical
 * DAG, including shared features, trainable coefficients and Adam slots.
 * No generated code is loaded or executed on the host.
 */
final class ControlLawSearch {
    static final String OP="cognition.development.investigate";
    static final String SCHEMA="asterion.control.relation-study/1";
    private static String text(JSONObject obj,String key)throws Exception{
        Object value=obj.get(key);
        if(!(value instanceof String)||((String)value).isBlank())throw new IllegalArgumentException(key+"_required");
        return (String)value;
    }
    private static double finite(double x){
        if(!Double.isFinite(x))throw new ArithmeticException("nonfinite_trial");
        return x;
    }
    private static double number(Object x){
        if(!(x instanceof Number))throw new IllegalArgumentException("numeric_observation_required");
        return finite(((Number)x).doubleValue());
    }
    private static int positive(JSONObject q,String key)throws Exception{
        int v=new java.math.BigDecimal(q.get(key).toString()).intValueExact();
        if(v<=0)throw new IllegalArgumentException("positive_"+key+"_required");
        return v;
    }
    private static void live(BooleanSupplier stop)throws InterruptedException{
        if(stop.getAsBoolean())throw new InterruptedException("investigation_stopped");
    }
    private static String pin(Object data)throws Exception{
        return ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(data));
    }
    private static void validatePort(JSONObject port)throws Exception{
        text(port,"id");text(port,"unit");text(port,"meaning");
        if(port.length()!=3)throw new IllegalArgumentException("exact_numerical_port_required");
    }
    private static final class Sample{
        final double[] input;
        final double target;
        final String split,id;
        Sample(JSONObject row,int width)throws Exception{
            JSONArray values=row.getJSONArray("input");
            if(values.length()!=width)throw new IllegalArgumentException("observation_shape_changed");
            input=new double[width];
            for(int i=0;i<width;i++)input[i]=number(values.get(i));
            target=number(row.get("target"));split=text(row,"partition");id=text(row,"id");
        }
    }
    private static final class Data {
        final JSONArray ports;
        final JSONObject output;
        final ArrayList<Sample> rows=new ArrayList<>();
        final Set<String> sources=new TreeSet<>();
        final double tolerance;
        final int degree,rounds;
        final JSONArray prior,probes;
        final BooleanSupplier stop;
        final Set<String> collisions=new TreeSet<>();
        Data(JSONObject q,JSONObject state,BooleanSupplier stop)throws Exception{
            this.stop=stop;probes=q.has("prospectiveInputs")?q.getJSONArray("prospectiveInputs"):new JSONArray();
            ports=q.getJSONArray("inputPorts");output=q.getJSONObject("outputPort");validatePort(output);
            degree=positive(q,"degree");rounds=positive(q,"rounds");
            tolerance=number(q.get("tolerance"));
            if(tolerance<0||ports.length()==0)throw new IllegalArgumentException("invalid_measurement_contract");
            Set<String> ids=new HashSet<>();
            for(int i=0;i<ports.length();i++){
                JSONObject port=ports.getJSONObject(i);validatePort(port);
                if(!ids.add(port.getString("id")))throw new IllegalArgumentException("duplicate_port");
            }
            JSONObject retained=q.optJSONObject("retainedLaw");
            if(retained==null)prior=new JSONArray();
            else{
                if(!pin(ports).equals(pin(retained.getJSONArray("inputPorts")))||!pin(output).equals(pin(retained.get("outputPort"))))
                    throw new IllegalArgumentException("incompatible_representation");
                prior=retained.getJSONArray("terms");JSONArray roots=retained.getJSONArray("sourceRoots");
                for(int i=0;i<roots.length();i++)sources.add(roots.getString(i));
            }
            JSONObject report=state.optJSONObject("repositoryReport");
            if(report!=null){
                JSONArray pins=report.getJSONArray("sourcePins");
                for(int i=0;i<pins.length();i++)sources.add(text(pins.getJSONObject(i),"sourceRoot"));
                JSONArray edges=report.getJSONArray("relationships");
                for(int i=0;i<edges.length();i++){
                    live(stop);JSONObject evidence=edges.getJSONObject(i).optJSONObject("evidence");
                    if(evidence!=null&&evidence.has("sourceRoot"))sources.add(text(evidence,"sourceRoot"));
                }
                JSONArray traces=report.getJSONObject("traceEvidence").getJSONArray("sources");
                for(int i=0;i<traces.length();i++)sources.add(text(traces.getJSONObject(i),"sourceRoot"));
            }
            Map<String,String> partitions=new HashMap<>();
            for(String root:sources)partitions.put(root,"exposed");
            JSONArray observations=q.getJSONArray("observations");
            Set<String> rowIds=new HashSet<>();Map<String,Sample> identical=new HashMap<>();
            int fit=0;
            for(int i=0;i<observations.length();i++){
                live(stop);JSONObject row=observations.getJSONObject(i);
                Sample s=new Sample(row,ports.length());
                if(!rowIds.add(s.id)||!Set.of("fit","development","retention").contains(s.split))
                    throw new IllegalArgumentException("explicit_disjoint_development_evidence_required");
                String root=text(row,"sourceRoot");
                JSONArray roots=new JSONArray().put(root),parents=row.optJSONArray("sourceRoots");
                if(parents!=null)for(int j=0;j<parents.length();j++)roots.put(parents.getString(j));
                for(int j=0;j<roots.length();j++){
                    String origin=roots.getString(j),existing=partitions.putIfAbsent(origin,s.split);
                    if(origin.isBlank()||existing!=null&&!existing.equals(s.split)&&!(existing.equals("exposed")&&s.split.equals("fit")))
                        throw new IllegalArgumentException("contaminated_source_closure");
                    sources.add(origin);
                }
                if(s.split.equals("fit")){
                    fit++;
                    Sample before=identical.putIfAbsent(Arrays.toString(s.input),s);
                    if(before!=null&&Math.abs(before.target-s.target)>2*tolerance){
                        collisions.add(s.id);collisions.add(before.id);
                    }
                }
                rows.add(s);
            }
            if(fit<2||!partitions.containsValue("development")||!partitions.containsValue("retention"))
                throw new IllegalArgumentException("missing_fit_development_or_retention_evidence");
        }
    }
    private static double feature(JSONArray slots,double[] x)throws Exception{
        double product=1;
        for(int i=0;i<slots.length();i++)product=finite(product*x[slots.getInt(i)]);
        return product;
    }
    static double apply(JSONArray terms,double[] input,int skip)throws Exception{
        double y=0;
        for(int i=0;i<terms.length();i++)if(i!=skip){
            JSONObject t=terms.getJSONObject(i);
            y=finite(y+finite(feature(t.getJSONArray("slots"),input)*number(t.get("gain"))));
        }
        return y;
    }
    // Nondecreasing multi-indices enumerate commutative products once, by
    // degree. [] is the intercept. Saved state is the next exact candidate.
    private static JSONArray next(JSONArray slots,int width,int degree)throws Exception{
        for(int i=slots.length()-1;i>=0;i--){
            int z=slots.getInt(i)+1;
            if(z<width){for(int j=i;j<slots.length();j++)slots.put(j,z);return slots;}
        }
        if(slots.length()>=degree)return null;
        JSONArray result=new JSONArray();for(int i=0;i<=slots.length();i++)result.put(0);
        return result;
    }
    private static JSONObject trial(Data data,JSONArray terms,JSONArray slots)throws Exception{
        double norm=0,dot=0;
        for(Sample r:data.rows)if(r.split.equals("fit")){
            live(data.stop);double value=feature(slots,r.input);
            double residual=finite(r.target-apply(terms,r.input,-1));
            dot=finite(dot+finite(residual*value));norm=finite(norm+finite(value*value));
        }
        if(norm==0)return null;
        double gain=finite(dot/norm),benefit=finite(dot*gain);
        if(benefit<=0||gain==0)return null;
        return new JSONObject().put("gain",gain).put("slots",new JSONArray(slots.toString())).put("fitReduction",benefit);
    }
    private static JSONObject assess(Data data,JSONArray terms,int omit,JSONArray before)throws Exception{
        JSONArray failures=new JSONArray(),regressions=new JSONArray(),values=new JSONArray();
        double max=0;String worst="";int improved=0;
        for(Sample r:data.rows){
            live(data.stop);
            try{
                double y=apply(terms,r.input,omit),error=finite(Math.abs(y-r.target));
                double base=finite(Math.abs(apply(before,r.input,-1)-r.target));
                if(error>data.tolerance)failures.put(r.id);
                if("retention".equals(r.split)&&error>base)regressions.put(r.id);
                if("development".equals(r.split)&&error<base)improved++;
                if(error>max){max=error;worst=r.id;}
                values.put(new JSONObject().put("id",r.id).put("partition",r.split).put("prediction",y)
                    .put("error",error).put("baselineError",base));
            }catch(ArithmeticException invalid){
                failures.put(r.id);if("retention".equals(r.split))regressions.put(r.id);
                values.put(new JSONObject().put("id",r.id).put("failure","nonfinite"));
            }
        }
        return new JSONObject().put("observations",values).put("failed",failures).put("retentionRegressions",regressions)
            .put("improvedDevelopmentConditions",improved).put("worst",worst)
            .put("passes",failures.length()==0&&regressions.length()==0);
    }
    private static int node(JSONArray nodes,JSONObject op){
        int i=nodes.length();
        try{nodes.put(new JSONObject().put("id","node-"+i).put("operation",op));return i;}
        catch(org.json.JSONException e){throw new IllegalArgumentException(e);}
    }
    private static int binary(JSONArray nodes,String kind,int left,int right)throws Exception{
        return node(nodes,new JSONObject().put("kind",kind).put("left",left).put("right",right));
    }
    private static JSONObject model(Data data,JSONArray terms)throws Exception{
        JSONArray nodes=new JSONArray(),params=new JSONArray();Map<String,Integer> prefixes=new HashMap<>();
        for(int i=0;i<data.ports.length();i++)node(nodes,new JSONObject().put("kind","input").put("slot",i));
        int sum=node(nodes,new JSONObject().put("kind","constant").put("value",0));
        int one=node(nodes,new JSONObject().put("kind","constant").put("value",1));
        for(int i=0;i<terms.length();i++){
            live(data.stop);JSONObject t=terms.getJSONObject(i);JSONArray slots=t.getJSONArray("slots");
            int product=one;
            for(int j=0;j<slots.length();j++){
                int right=slots.getInt(j);String key=product+"/"+right;
                Integer cached=prefixes.get(key);
                if(cached==null){cached=binary(nodes,"mul",product,right);prefixes.put(key,cached);}
                product=cached;
            }
            params.put(new JSONObject().put("id","gain-"+i).put("value",t.getDouble("gain")).put("trainable",true)
                .put("first",0).put("second",0).put("clock",0));
            int gain=node(nodes,new JSONObject().put("kind","parameter").put("slot",i));
            sum=binary(nodes,"add",sum,binary(nodes,"mul",product,gain));
        }
        return new JSONObject().put("schema","asterion.control.numerical-model/1")
            .put("inputPorts",data.ports).put("outputPorts",new JSONArray().put(data.output))
            .put("nodes",nodes).put("outputs",new JSONArray().put(sum)).put("parameters",params)
            .put("optimizer",new JSONObject().put("learningRate",0.001).put("beta1",0.9).put("beta2",0.999).put("epsilon",1e-8))
            .put("updates",0).put("sourceRoots",new JSONArray(data.sources)).put("predecessor",JSONObject.NULL);
    }
    private static JSONObject suspend(JSONObject state,long used,String phase)throws Exception{
        JSONObject progress=new JSONObject().put("phase",phase).put("zeroProgress",used==0).put("trialsThisGrant",used)
            .put("trials",state.optLong("trials")).put("round",state.optInt("round"))
            .put("verifiedRows",state.optInt("verifiedRows"));
        return new JSONObject().put("schema",SCHEMA).put("state","suspended").put("complete",false)
            .put("checkpoint",state).put("progress",progress).put("objectiveComplete",false);
    }
    // Compare the greedy sequence with a simultaneous projection onto the
    // newly discovered features. Keep the retained law bit-for-bit fixed.
    // Givens QR updates the triangular factor with one row at a time without
    // squaring the condition number or retaining an observation matrix.
    private static double loss(Data d,JSONArray terms)throws Exception{
        double norm=0;
        for(Sample r:d.rows)if("fit".equals(r.split)){
            live(d.stop);norm=finite(Math.hypot(norm,r.target-apply(terms,r.input,-1)));
        }
        return norm;
    }
    private static JSONObject projection(Data d,JSONArray terms)throws Exception{
        int start=d.prior.length(),k=terms.length()-start;
        JSONObject report=new JSONObject().put("method","joint Givens QR").put("frozenTerms",start)
            .put("columns",k).put("selected",false).put("selectionEvidence","fit only");
        if(k<2)return report.put("state","no joint coefficients");
        double[][] upper=new double[k][k+1];
        double[] row=new double[k+1],solution=new double[k];
        double largest=0;int samples=0;
        try{
            for(Sample r:d.rows)if("fit".equals(r.split)){
                live(d.stop);samples++;
                row[k]=finite(r.target-apply(d.prior,r.input,-1));
                for(int i=0;i<k;i++)row[i]=feature(terms.getJSONObject(start+i).getJSONArray("slots"),r.input);
                for(int i=0;i<k;i++){
                    live(d.stop);double magnitude=finite(Math.hypot(upper[i][i],row[i]));
                    if(magnitude==0)continue;
                    largest=Math.max(largest,magnitude);
                    double c=upper[i][i]/magnitude,s=row[i]/magnitude;
                    upper[i][i]=magnitude;
                    for(int j=i+1;j<=k;j++){
                        double a=upper[i][j],b=row[j];
                        upper[i][j]=finite(c*a+s*b);row[j]=finite(c*b-s*a);
                    }
                }
            }
            double threshold=Math.ulp(largest)*Math.max(k,samples);
            for(int i=k-1;i>=0;i--){
                live(d.stop);
                if(upper[i][i]<=threshold)return report.put("state","rank unresolved").put("column",i);
                double y=upper[i][k];
                for(int j=i+1;j<k;j++)y=finite(y-upper[i][j]*solution[j]);
                solution[i]=finite(y/upper[i][i]);
            }
            JSONArray adjusted=new JSONArray(terms.toString());
            for(int i=0;i<k;i++){
                JSONObject term=adjusted.getJSONObject(start+i);
                term.put("greedyGain",term.get("gain")).put("gain",solution[i]);
                term.put("greedyFitReduction",term.remove("fitReduction"));
            }
            double before=loss(d,terms),after=loss(d,adjusted);
            // Leave ties and numerically indistinguishable controls unchanged.
            return report.put("state","compared").put("greedyFitNorm",before).put("jointFitNorm",after)
                .put("selected",before-after>Math.ulp(before)*Math.max(samples,k)).put("alternative",adjusted);
        }catch(ArithmeticException invalid){return report.put("state","nonfinite");}
    }
    // Decide which unmeasured intervention would most distinguish the
    // competing computations. No target, outcome or execution permission is
    // attached. Exclude points used anywhere in this study.
    private static JSONObject discriminate(Data d,JSONArray terms,JSONArray control)throws Exception{
        if(d.probes.length()==0)return null;
        HashSet<String> seen=new HashSet<>();
        for(Sample r:d.rows)seen.add(Arrays.toString(r.input));
        double gap=0;JSONObject best=null;
        for(int i=0;i<d.probes.length();i++){
            live(d.stop);
            JSONArray raw=d.probes.getJSONArray(i);
            if(raw.length()!=d.ports.length())throw new IllegalArgumentException("probe_shape_changed");
            double[] x=new double[raw.length()];
            for(int j=0;j<x.length;j++)x[j]=number(raw.get(j));
            if(!seen.add(Arrays.toString(x)))continue;
            try{
                double a=apply(terms,x,-1),b=apply(control,x,-1),span=finite(Math.abs(a-b));
                if(span>gap&&span>2*d.tolerance){
                    best=new JSONObject().put("input",raw).put("candidatePrediction",a).put("controlPrediction",b)
                        .put("difference",span).put("tolerance",d.tolerance).put("outcomeObserved",false).put("executionAuthorized",false);
                    gap=span;
                }
            }catch(ArithmeticException unavailable){/* outside this finite representation */}
        }
        return best;
    }
    // The host imports the frozen predictions only from a prior completed
    // investigation. New evidence cannot edit their tolerance or identity.
    static JSONObject review(JSONObject proposal,JSONArray observations,JSONArray oldSources,BooleanSupplier stop)throws Exception{
        Set<String> exposed=new HashSet<>();
        for(int i=0;i<oldSources.length();i++)exposed.add(oldSources.getString(i));
        JSONArray matches=new JSONArray(),excluded=new JSONArray();
        double tolerance=number(proposal.get("tolerance")),candidate=number(proposal.get("candidatePrediction")),
            control=number(proposal.get("controlPrediction"));
        String input=pin(proposal.get("input"));
        boolean supports=false,opposes=false,neither=false;
        for(int i=0;i<observations.length();i++){
            live(stop);JSONObject row=observations.getJSONObject(i);
            if(!input.equals(pin(row.get("input"))))continue;
            boolean shared=exposed.contains(text(row,"sourceRoot"));
            JSONArray roots=row.optJSONArray("sourceRoots");
            if(roots!=null)for(int j=0;j<roots.length();j++)shared|=exposed.contains(roots.getString(j));
            if(shared||!"development".equals(row.get("partition"))){excluded.put(text(row,"id"));continue;}
            double target=number(row.get("target"));
            boolean a=Math.abs(candidate-target)<=tolerance,b=Math.abs(control-target)<=tolerance;
            supports|=a&&!b;opposes|=b&&!a;neither|=(!a&&!b);
            matches.put(new JSONObject().put("id",text(row,"id")).put("sourceRoot",text(row,"sourceRoot"))
                .put("observed",target).put("candidatePassed",a).put("controlPassed",b));
        }
        String status=matches.length()==0?"awaiting-fresh-observation":
            supports&&opposes||neither&&(supports||opposes)?"conflicting-observations":
            neither?"both-refuted":opposes?"control-supported":supports?"candidate-supported":"inconclusive";
        return new JSONObject().put("state",status).put("observations",matches).put("excluded",excluded)
            .put("frozen",proposal).put("independentQualification",false).put("causalAttribution",false);
    }
    // Trace signatures are observational equivalence classes. Compare
    // coverage splits; don't mistake localization or rechecking a receipt
    // for a causal intervention on a live repository.
    static JSONObject investigateCoverage(JSONObject report,BooleanSupplier stop)throws Exception{
        JSONArray suspects=report.getJSONArray("rootCauseHypotheses"),required=report.getJSONArray("regressionObligations");
        TreeMap<String,TreeSet<String>> coverage=new TreeMap<>();
        TreeMap<String,JSONArray> same=new TreeMap<>();
        TreeSet<String> passing=new TreeSet<>(),uncovered=new TreeSet<>(),nodes=new TreeSet<>();
        for(int i=0;i<suspects.length();i++){
            live(stop);JSONObject row=suspects.getJSONObject(i);String id=text(row.getJSONObject("node"),"id");
            if(!nodes.add(id))throw new SecurityException("duplicate_suspect");
            TreeSet<String> hits=new TreeSet<>();
            for(String key:List.of("failedTraces","passingTraces")){
                JSONArray traces=row.getJSONArray(key);
                for(int j=0;j<traces.length();j++){
                    live(stop);String trace=traces.getString(j);
                    hits.add(trace);coverage.computeIfAbsent(trace,unused->new TreeSet<>()).add(id);
                    if(key.equals("passingTraces"))passing.add(trace);
                }
            }
            same.computeIfAbsent(new JSONArray(hits).toString(),unused->new JSONArray()).put(id);
        }
        for(int i=0;i<required.length();i++){
            live(stop);JSONObject item=required.getJSONObject(i);
            if("acquire-uncovered-regression-evidence".equals(item.getString("kind")))
                uncovered.add(text(item.getJSONObject("node"),"id"));
            JSONArray tests=item.optJSONArray("passingTraceIds");
            if(tests!=null)for(int j=0;j<tests.length();j++)passing.add(tests.getString(j));
        }
        JSONArray indistinguishable=new JSONArray();
        for(JSONArray group:same.values())if(group.length()>1)indistinguishable.put(group);
        long best=0;String contrast=null;
        for(Map.Entry<String,TreeSet<String>> entry:coverage.entrySet()){
            live(stop);long yes=entry.getValue().size(),separated=yes*(nodes.size()-yes);
            if(separated>best){best=separated;contrast=entry.getKey();}
        }
        JSONObject plan=new JSONObject().put("snapshotDigest",text(report,"snapshotDigest")).put("coveredHypotheses",nodes.size())
            .put("indistinguishable",indistinguishable).put("retainPassingTraces",new JSONArray(passing))
            .put("uncoveredNodes",new JSONArray(uncovered)).put("separatedPairs",best)
            .put("executionAuthorized",false).put("defectProven",false).put("outcomeObserved",false);
        if(contrast!=null){
            TreeSet<String> other=new TreeSet<>(nodes);other.removeAll(coverage.get(contrast));
            plan.put("contrastTrace",contrast).put("reached",new JSONArray(coverage.get(contrast))).put("notReached",new JSONArray(other));
        }
        return plan.put("nextInvestigation",indistinguishable.length()>0?"Collect independent coverage that separates the unresolved source locations":
            contrast!=null?"Compare the most discriminating trace on the original and a candidate revision":
            !uncovered.isEmpty()?"Acquire evidence for the uncovered change impact":
            nodes.size()==1?"Reproduce the observed failure with the source location isolated":"Acquire a revision-bound failing trace");
    }
    private static JSONObject finish(Data d,JSONObject state,JSONArray terms)throws Exception{
        JSONArray greedy=terms;
        JSONObject optimizer=projection(d,greedy);
        JSONArray alternative=optimizer.optJSONArray("alternative");
        boolean adjusted=optimizer.getBoolean("selected");
        if(adjusted)terms=alternative;
        JSONObject baseline=assess(d,d.prior,-1,d.prior),joint=assess(d,terms,-1,d.prior);
        if(alternative!=null){
            optimizer.put("greedy",adjusted?assess(d,greedy,-1,d.prior):joint)
                .put("refitted",adjusted?joint:assess(d,alternative,-1,d.prior));
        }
        JSONObject intervention=discriminate(d,terms,adjusted?greedy:d.prior);
        if(intervention!=null)intervention.put("control",adjusted?"greedy":"unchanged");
        JSONArray controls=new JSONArray();int required=0;
        for(int i=d.prior.length();i<terms.length();i++){
            JSONObject arm=assess(d,terms,i,d.prior);
            if(!arm.getBoolean("passes"))required++;
            controls.put(arm.put("omittedTerm",i));
        }
        boolean usable=joint.getBoolean("passes")&&joint.getInt("improvedDevelopmentConditions")>0&&d.collisions.isEmpty();
        JSONObject candidate=new JSONObject().put("terms",terms).put("sourceRoots",new JSONArray(d.sources))
            .put("inputPorts",d.ports).put("outputPort",d.output);
        String next=!d.collisions.isEmpty()?"Acquire a distinguishing measurement for the identical inputs or resolve inconsistent targets":
            joint.getJSONArray("retentionRegressions").length()>0?"Investigate interference on the regressed conditions":
            intervention!=null?"Measure the proposed input where predictions disagree before choosing a computation":
            usable?"Request independent validation on unexposed source roots":
            baseline.getBoolean("passes")?"Keep the predecessor and sample a new condition":
            "Measure the condition with the largest unresolved residual and compare a richer representation";
        JSONObject diagnosis=new JSONObject().put("conflictingFitIds",new JSONArray(d.collisions))
            .put("failedTrials",state.optLong("failedTrials")).put("ablationsRequiredForLoss",required)
            .put("jointOnlyOnMeasuredConditions",joint.getBoolean("passes")&&required>=2&&required==controls.length())
            .put("causeEstablished",false).put("optimizationExhausted",false).put("nextInvestigation",next)
            .put("condition",joint.getString("worst")).put("optimizerComparison",optimizer).put("proposedMeasurement",intervention);
        return new JSONObject().put("schema",SCHEMA).put("state","compared").put("complete",true)
            .put("objectiveComplete",false).put("candidate",candidate).put("candidateRevision",pin(candidate))
            .put("baseline",baseline).put("joint",joint).put("ablations",controls).put("diagnosis",diagnosis)
            .put("repositoryReport",state.optJSONObject("repositoryReport")).put("trials",state.optLong("trials"))
            .put("numericalModel",model(d,terms)).put("reusableForDevelopment",usable)
            .put("retainedTerms",d.prior.length()).put("independentQualification",false).put("activationAuthorized",false);
    }
    static JSONObject slice(JSONObject q,JSONObject state,BooleanSupplier stop)throws Exception{
        live(stop);JSONObject grant=q.getJSONObject("grant");long bytes=grant.getLong("memoryBytes");
        long minimum=48L*(q.toString().length()+(long)state.toString().length());
        if(minimum>bytes)return suspend(state,0,"memory").put("blocker",new JSONObject().put("kind","memory")
            .put("minimumMemoryBytes",minimum));
        Data d=new Data(q,state,stop);
        JSONArray terms=state.optJSONArray("terms");
        if(terms==null){terms=new JSONArray(d.prior.toString());state.put("terms",terms);}
        JSONArray slots=state.optJSONArray("slots");
        if(slots==null)slots=new JSONArray();
        long steps=grant.optLong("steps",64),work=grant.optLong("primitiveWork",1000000),done=0;
        while(state.optInt("round")<d.rounds){
            live(stop);
            long cost=32L+slots.length()*2L;
            for(int i=0;i<terms.length();i++)cost=Math.addExact(cost,8L+terms.getJSONObject(i).getJSONArray("slots").length()*2L);
            cost=Math.multiplyExact(cost,d.rows.size());
            if(steps<=done||work<cost){
                state.put("slots",slots);
                if(done>0)return suspend(state,done,"enumerate");
                return suspend(state,0,"enumerate").put("blocker",new JSONObject().put("kind","primitive-grant").put("requestedPrimitiveWork",cost));
            }
            work-=cost;done++;
            JSONObject best=state.optJSONObject("best");
            try{
                JSONObject candidate=trial(d,terms,slots);
                if(candidate!=null&&(best==null||candidate.getDouble("fitReduction")>best.getDouble("fitReduction")))
                    state.put("best",candidate);
            }catch(ArithmeticException bad){
                state.put("failedTrials",Math.addExact(state.optLong("failedTrials"),1));
            }
            state.put("trials",Math.addExact(state.optLong("trials"),1));
            slots=next(slots,d.ports.length(),d.degree);
            if(slots==null){
                best=state.optJSONObject("best");if(best==null)break;
                terms.put(best);state.remove("best");state.put("round",state.optInt("round")+1);slots=new JSONArray();
            }
        }
        long columns=terms.length()-d.prior.length();
        long triangle=Math.multiplyExact(columns,columns+1);
        long reports=Math.multiplyExact((long)d.rows.size(),4L+columns);
        long units=Math.addExact(Math.multiplyExact(reports+2L*d.probes.length(),64L+terms.toString().length()),
            Math.multiplyExact(Math.multiplyExact(triangle,12L),d.rows.size()));
        long footprint=Math.addExact(minimum,Math.addExact(Math.multiplyExact(reports,4096L),Math.multiplyExact(triangle,32L)));
        if(footprint>bytes||units>work){
            state.put("round",d.rounds).put("slots",slots);
            if(done>0)return suspend(state,done,"matched-comparison");
            return suspend(state,0,"matched-comparison").put("blocker",new JSONObject()
                .put("kind",footprint>bytes?"memory":"primitive-grant").put("requestedPrimitiveWork",units)
                .put("minimumMemoryBytes",footprint));
        }
        return finish(d,state,terms);
    }
    // All child requests are reconstructed here, including the repository
    // cursor. The public Work request cannot inject a trusted checkpoint.
    static JSONObject run(JSONObject q,BooleanSupplier stop,ControlNativeCognition.Kernel kernel)throws Exception{
        JSONObject state=q.optJSONObject("checkpoint");
        state=state==null?new JSONObject():new JSONObject(state.toString());
        JSONObject grant=q.getJSONObject("grant");
        if(q.has("repository")&&!state.has("repositoryReport")){
            JSONObject child=new JSONObject().put("requestId",q.getString("requestId")).put("grant",grant);
            if(state.has("repositoryCursor")){
                child.put("operation","cognition.engineering.repository.graph.resume").put("checkpoint",state.getJSONObject("repositoryCursor"));
            }else{
                child.put("operation","cognition.engineering.repository.graph");
                for(String k:List.of("repository","revision","files","links","changes","traces"))if(q.has(k))child.put(k,q.get(k));
            }
            live(stop);JSONObject result=kernel.call(child);
            if(!result.getBoolean("complete")){
                state.put("repositoryCursor",result.getJSONObject("checkpoint"));
                return suspend(state,result.getJSONObject("progress").getLong("workThisGrant"),"repository")
                    .put("blocker",result.opt("blocker"));
            }
            state.remove("repositoryCursor");state.put("repositoryReport",result.getJSONObject("report"));
            return suspend(state,1,"formulate");
        }
        if(state.has("repositoryReport")&&!state.has("sourceInvestigation")){
            JSONObject report=state.getJSONObject("repositoryReport");
            long footprint=Math.multiplyExact((long)report.toString().length(),96L);
            if(footprint>grant.getLong("memoryBytes"))return suspend(state,0,"trace-contrast")
                .put("blocker",new JSONObject().put("kind","memory").put("minimumMemoryBytes",footprint));
            state.put("sourceInvestigation",investigateCoverage(report,stop));
            return suspend(state,1,"compare-architectures");
        }
        if(!state.has("comparison")){
            JSONObject comparison=slice(q,state,stop);
            if(!comparison.optBoolean("complete"))return comparison;
            comparison.put("sourceInvestigation",state.optJSONObject("sourceInvestigation"));
            if(q.has("frozenMeasurement")){
                JSONObject appraisal=review(q.getJSONObject("frozenMeasurement"),q.getJSONArray("observations"),
                    q.getJSONObject("retainedLaw").getJSONArray("sourceRoots"),stop);
                comparison.getJSONObject("diagnosis").put("priorPredictionReview",appraisal);
                if(Set.of("conflicting-observations","both-refuted","control-supported").contains(appraisal.getString("state"))){
                    comparison.put("reusableForDevelopment",false);
                    comparison.getJSONObject("diagnosis").put("nextInvestigation","Reconcile the failed prospective prediction before reuse");
                }
            }
            state.put("comparison",comparison);
            return suspend(state,1,"prepare-native-model");
        }
        JSONObject comparison=state.getJSONObject("comparison");
        JSONObject child=new JSONObject().put("grant",grant).put("requestId",q.getString("requestId"));
        if(!state.has("model")){
            live(stop);JSONObject prepared=kernel.call(child.put("operation","cognition.development.numerical.prepare")
                .put("model",comparison.getJSONObject("numericalModel")));
            if(!"prepared".equals(prepared.opt("state")))throw new SecurityException("native_model_preparation_required");
            state.put("model",prepared.getJSONObject("model")).put("verifiedRows",0);
            comparison.remove("numericalModel");
            return suspend(state,1,"verify-native-output");
        }
        // One invocation per quantum. A crash can repeat a pure prediction,
        // never a host action. Neither the target nor a scorer enters JNI.
        JSONObject model=state.getJSONObject("model");
        int index=state.getInt("verifiedRows");
        JSONArray rows=q.getJSONArray("observations");
        if(index<rows.length()){
            JSONObject row=rows.getJSONObject(index);live(stop);
            JSONObject receipt=kernel.call(child.put("operation","cognition.development.numerical.predict")
                .put("model",model).put("input",row.getJSONArray("input")));
            JSONObject measured=comparison.getJSONObject("joint").getJSONArray("observations").getJSONObject(index);
            if(!model.getString("digest").equals(receipt.getString("modelRevision"))||
               !row.getString("id").equals(measured.getString("id"))||
               measured.getDouble("prediction")!=receipt.getJSONArray("result").getDouble(0))
                throw new SecurityException("native_prediction_diverged");
            state.put("verifiedRows",++index);
            if(index<rows.length())return suspend(state,1,"verify-native-output");
            if(state.has("repositoryReport"))return suspend(state,1,"forecast");
        }
        if(state.has("repositoryReport")){
            JSONObject report=state.getJSONObject("repositoryReport");
            JSONObject impact=report.getJSONObject("impact");
            Map<String,Integer> facts=Map.of("affectedUnits",impact.getJSONArray("affectedUnits").length(),
                "affectedNodes",impact.getJSONArray("affectedNodes").length(),"dependencies",report.getJSONArray("relationships").length(),
                "failedTraces",report.getJSONObject("traceEvidence").getInt("failed"),"sourceUnits",report.getJSONArray("sourcePins").length());
            JSONArray ports=q.getJSONArray("inputPorts"),features=new JSONArray();
            for(int i=0;i<ports.length();i++){
                JSONObject p=ports.getJSONObject(i);
                if(!"count".equals(p.getString("unit"))||!facts.containsKey(p.getString("meaning")))
                    throw new IllegalArgumentException("unsupported_repository_feature");
                features.put(facts.get(p.getString("meaning")));
            }
            if(comparison.getBoolean("reusableForDevelopment")){
                live(stop);JSONObject predicted=kernel.call(new JSONObject().put("operation","cognition.development.numerical.predict")
                    .put("requestId",q.getString("requestId")).put("grant",grant).put("model",model).put("input",features));
                if(!model.getString("digest").equals(predicted.getString("modelRevision")))throw new SecurityException("source_model_changed");
                comparison.put("engineeringForecast",new JSONObject().put("input",features).put("snapshotDigest",report.getString("snapshotDigest"))
                    .put("estimate",predicted.getJSONArray("result").get(0)).put("port",q.getJSONObject("outputPort"))
                    .put("outcomeObserved",false).put("actionsAuthorized",false));
            }
        }
        return comparison.put("model",model).put("verifiedRows",index).put("objectiveComplete",true)
            .put("completedObjective","developmental comparison and native replay only");
    }
    private static final java.util.regex.Pattern MEASURED=java.util.regex.Pattern.compile(
        "([+-]?(?:[0-9]+(?:\\.[0-9]*)?|\\.[0-9]+)(?:[eE][+-]?[0-9]+)?)([^0-9\\s].*)?");
    private static final Map<String,Map<String,Integer>> SCALES=Map.of(
        "time",Map.of("ms",1,"s",1000,"min",60000,"h",3600000),
        "length",Map.of("mm",1,"cm",10,"m",1000,"km",1000000),
        "mass",Map.of("mg",1,"g",1000,"kg",1000000),
        "bytes",Map.of("B",1,"KiB",1024,"MiB",1048576));
    private static double measured(String token,String to)throws Exception{
        java.util.regex.Matcher m=MEASURED.matcher(token);
        if(!m.matches())throw new IllegalArgumentException("Enter a decimal measurement and optional unit.");
        java.math.BigDecimal decimal=new java.math.BigDecimal(m.group(1));
        String from=m.group(2)==null?to:m.group(2);
        if(!from.equals(to)){
            Map<String,Integer> scales=null;
            for(Map<String,Integer> group:SCALES.values())if(group.containsKey(from)&&group.containsKey(to))scales=group;
            if(scales==null)throw new IllegalArgumentException("Cannot convert "+from+" to "+to+".");
            decimal=decimal.multiply(java.math.BigDecimal.valueOf(scales.get(from)))
                .divide(java.math.BigDecimal.valueOf(scales.get(to)),java.math.MathContext.DECIMAL128);
        }
        double value=decimal.doubleValue();
        if(!Double.isFinite(value)||value==0&&decimal.signum()!=0)throw new IllegalArgumentException("Measurement outside binary64 range.");
        return value;
    }
    private static JSONObject port(String declaration)throws Exception{
        String[] parts=declaration.trim().split("\\s+");
        if(parts.length!=2)throw new IllegalArgumentException("Each field needs a name and a unit.");
        return new JSONObject().put("id",parts[0]).put("meaning",parts[0]).put("unit",parts[1]);
    }
    static JSONObject workRequest(JSONObject parent,String project,String inputs,String output,String data,String search)throws Exception{
        JSONObject request=new JSONObject().put("operation",OP);
        JSONArray ports=new JSONArray(),rows=new JSONArray(),probes=new JSONArray();
        JSONObject target;
        if(parent==null){
            for(String line:inputs.split("\\R"))if(!line.isBlank())ports.put(port(line));
            if(ports.length()==0)throw new IllegalArgumentException("Declare at least one input.");
            target=port(output);request.put("project",project.isBlank()?"General":project.trim());
        }else{
            JSONObject prior=parent.getJSONObject("request"),result=parent.getJSONObject("result");
            if(!OP.equals(prior.get("operation"))||!result.getBoolean("reusableForDevelopment"))throw new IllegalArgumentException("Study unavailable.");
            ports=prior.getJSONArray("inputPorts");target=prior.getJSONObject("outputPort");
            request.put("project",prior.getString("project")).put("reuseTask",parent.getString("id"))
                .put("reuseRevision",result.getString("candidateRevision"));
            if(prior.has("conversation_id"))request.put("conversation_id",prior.get("conversation_id"));
        }
        String[] settings=search.trim().split("\\s+");
        if(settings.length!=3)throw new IllegalArgumentException("Specify degree, rounds and tolerance.");
        int degree=Integer.parseInt(settings[0]),rounds=Integer.parseInt(settings[1]);
        double tolerance=measured(settings[2],target.getString("unit"));
        if(degree<=0||rounds<=0||tolerance<0)throw new IllegalArgumentException("Use positive search sizes and nonnegative tolerance.");
        int number=0,fit=0,development=0,retention=0;Map<String,String> origins=new HashMap<>();
        for(String line:data.split("\\R")){
            number++;if(line.isBlank())continue;
            String[] fields=line.trim().split("\\s+");boolean prospective=fields[0].equals("probe");
            if(fields.length!=ports.length()+(prospective?1:3))throw new IllegalArgumentException("Check the values on line "+number+".");
            JSONArray x=new JSONArray();
            for(int i=0;i<ports.length();i++)x.put(measured(fields[i+(prospective?1:2)],ports.getJSONObject(i).getString("unit")));
            if(prospective){probes.put(x);continue;}
            switch(fields[0]){
                case "fit":fit++;break;
                case "development":development++;break;
                case "retention":retention++;break;
                default:throw new IllegalArgumentException("Unknown evidence partition on line "+number+".");
            }
            String origin=origins.putIfAbsent(fields[1],fields[0]);
            if(origin!=null&&!origin.equals(fields[0]))throw new IllegalArgumentException("Keep source roots separate across partitions.");
            rows.put(new JSONObject().put("id","measurement-"+number).put("partition",fields[0]).put("sourceRoot",fields[1])
                .put("input",x).put("target",measured(fields[fields.length-1],target.getString("unit"))).put("original",line));
        }
        if(fit<2||development==0||retention==0)throw new IllegalArgumentException("Include two fit rows, a development row and a retention row.");
        return request.put("degree",degree).put("rounds",rounds).put("tolerance",tolerance)
            .put("inputPorts",ports).put("outputPort",target).put("observations",rows).put("prospectiveInputs",probes)
            .put("representation","decimal measurements converted to approximate binary64 in the declared units");
    }
    private ControlLawSearch(){}
}
