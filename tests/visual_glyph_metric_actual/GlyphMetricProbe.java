package com.asterion.control;
import java.awt.Font;import java.io.*;import java.nio.file.*;import java.util.*;
import org.json.JSONObject;
/** Original font raster groups never overlap across acquisition, selection,
 * and evaluation. Exact weighted-model serialization follows actual held
 * metrics rather than assuming improvement. */
public class GlyphMetricProbe{
 public static void main(String[] args)throws Exception{
    var fit=ChartEvidenceProbe.samples(new Font[]{new Font("SansSerif",0,28),new Font("SansSerif",1,35),new Font("Serif",0,32),new Font("Monospaced",0,26),new Font("Dialog",0,24),new Font("Serif",1,39),new Font("DialogInput",1,30)});
    var selection=ChartEvidenceProbe.samples(new Font[]{new Font("SansSerif",0,37),new Font("Serif",1,29),new Font("Monospaced",1,31)});
    var evaluation=ChartEvidenceProbe.samples(new Font[]{new Font("DialogInput",0,44),new Font("Serif",1,46),new Font("Monospaced",0,39),new Font("SansSerif",0,47)});
    var old=ControlVisualGlyphModel.learn(fit,selection,evaluation,()->false);var metric=ControlVisualGlyphMetric.learn(fit,selection,evaluation,old,()->false);
    var baseline=metric.baseline();var candidate=metric.candidate();
    if(metric.candidateActivated()&&(candidate.evaluationCorrect()<=baseline.evaluationCorrect()||candidate.evaluationWrong()>baseline.evaluationWrong()))throw new AssertionError("unqualified activation");
    var bytes=new ByteArrayOutputStream();try(var stream=new DataOutputStream(bytes)){metric.model().write(stream);}
    var reloaded=ControlVisualGlyphModel.read(new DataInputStream(new ByteArrayInputStream(bytes.toByteArray())),32L<<20,()->false);
    if(!metric.model().revision.equals(reloaded.revision))throw new AssertionError("learned original glyph model revision changed");
    for(var e:evaluation){var a=metric.model().recognize(e.feature(),()->false);var b=reloaded.recognize(e.feature(),()->false);if(!a.equals(b))throw new AssertionError("actual reload changed held recognition");}
    var report=new JSONObject().put("fitSamples",fit.size()).put("selectionSamples",selection.size()).put("evaluationSamples",evaluation.size()).put("baseline",new JSONObject().put("correct",baseline.evaluationCorrect()).put("wrong",baseline.evaluationWrong()).put("accepted",baseline.evaluationAccepted()).put("total",baseline.evaluationExamples())).put("candidate",new JSONObject().put("correct",candidate.evaluationCorrect()).put("wrong",candidate.evaluationWrong()).put("accepted",candidate.evaluationAccepted()).put("total",candidate.evaluationExamples())).put("selectionCorrectBaseline",metric.baselineSelectionCorrect()).put("selectionCorrectMetric",metric.selectedMetricSelectionCorrect()).put("selectionCount",metric.selectionCount()).put("strength",metric.strength()).put("candidateActivated",metric.candidateActivated()).put("exactReloadAllEvaluationSamples",true).put("externalModel",false);
    Files.writeString(Path.of(args[0]),report.toString(2));System.out.println(report.toString(2));
 }
}
