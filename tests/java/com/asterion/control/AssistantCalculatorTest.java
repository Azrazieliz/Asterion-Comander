package com.asterion.control;
import java.math.BigDecimal;
public final class AssistantCalculatorTest {
    private static void equal(String expected,String actual){
        if(!expected.equals(actual))throw new AssertionError(expected+" != "+actual);
    }
    private static void rejects(String text){
        try{AssistantCalculator.calculate(text);throw new AssertionError("accepted "+text);}
        catch(IllegalArgumentException|ArithmeticException expected){}
    }
    private static void rejectsExponent(String expression){
        rejects(expression);
        AssistantCalculator.DirectReceipt direct=AssistantCalculator.directQuestion("Calculate "+expression);
        if(direct==null||direct.verified||!direct.answer.contains("No result was certified"))
            throw new AssertionError("Invalid exponent reached direct answer: "+expression);
        AssistantCalculator.Receipt tool=AssistantCalculator.evaluate(
            "```asterion_calculation\nexpression|"+expression+"\n```");
        if(tool==null||tool.ok())throw new AssertionError("Invalid exponent reached tool: "+expression);
    }
    private static void comparisonBoundaries(){
        // Different dates and phone numbers can produce the same subtraction.
        // A comparison must not turn them into a verified arithmetic answer.
        for(String request:new String[]{"Is 2026-12-04 less than 2026-12-05?",
                "2026-12-04 = 2026-11-05","2010 = 2026-12-04","04/12/2026 < 05/12/2026",
                "Is 04 / 12 / 2026 equal to 01 / 03 / 2026?","Is 0 less than 2026\u202f/\u202f12\u202f/\u202f04?",
                "What is 2026-12-04 and is it equal to 2010?","What's 04-12-2026?",
                "What is 2026-12-05.","What is 01-23-45-67-89.","2026/02/04.",
                "Is 2020 greater than 2026-12-05.","What is 0 and is it < 123-456-7890.",
                "Is 123-456-7890 equal to 123-455-7891?","0 > 01-23-45-67-89",
                "Is 01/02/25 equal to 02/04/25?","04-12-26 = 05-12-27",
                "Is 1/2/25 greater than 1/1/25?","What is 1-2-25 and is it > 1-1-25.",
                "13 / 4 / 26 < 14 / 4 / 26","4/13/26 ≤ 4/14/26"})
            if(AssistantCalculator.looksDirect(request)||AssistantCalculator.directQuestion(request)!=null)
                throw new AssertionError("Identifier mistaken for arithmetic: "+request);
        for(String request:new String[]{"Calculate 2026-12-04 = 2010","Compute 123-456-7890 = -8223",
                "Evaluate 04/12/2024 > 0","Is (2026-12-04) greater than (2026-12-05)?",
                "12/3/2 = 2","Is 7200 / 60 / 60 equal to 2?","Is 42-11 greater than 30?",
                "Is 1/2/25 = 0.02?","Calculate 1/2/25 < 1/1/25","Is (1-2-25) < (1-1-25)?",
                "Is 2/8/25 < 16/16/25?","1-2-25 < 32-1-25",
                "2026-12/4 = 2023","Is -3 greater than -4?","64/16/02 = 2"}){
            AssistantCalculator.DirectReceipt receipt=AssistantCalculator.directQuestion(request);
            if(receipt==null)throw new AssertionError("Arithmetic comparison excluded: "+request);
            if(request.startsWith("Evaluate ")){
                if(receipt.verified||!receipt.answer.contains("not certified"))
                    throw new AssertionError("Rounded division incorrectly certified");
            }else if(!receipt.verified||!receipt.answer.contains("Yes. "))
                throw new AssertionError("Arithmetic comparison changed: "+request);
        }
    }
    private static void sentencePeriods(){
        for(String question:new String[]{"What is 1.5 + 2.5","What is sqrt(25)","Is -3 < -2.5",
                "What is √64 ÷ 0.125 + 1.11 and is it > 65.9","Calculate sqrt(2)","Calculate 2026-12-05"}){
            AssistantCalculator.DirectReceipt plain=AssistantCalculator.directQuestion(question+"?");
            AssistantCalculator.DirectReceipt dotted=AssistantCalculator.directQuestion(question+".");
            if(plain==null||dotted==null||plain.verified!=dotted.verified)
                throw new AssertionError("Sentence period changed the arithmetic route: "+question);
            equal(plain.answer,dotted.answer);
        }
        AssistantCalculator.DirectReceipt malformed=AssistantCalculator.directQuestion("What is 2..");
        if(malformed!=null&&malformed.verified)throw new AssertionError("Repeated periods admitted");
        receiptAccuracy("2.","2",true); // A literal trailing decimal point is still part of the tool expression.
        rejects("1.5+2.5.");rejects("sqrt(25).");
    }
    private static void symbolicQuestions(){
        for(String[] pair:new String[][]{
                {"65.9 − 65.11?","What is 65.9 - 65.11?"},{"−3−−4","Calculate -3--4"},
                {".5\u202f−\u00a01.25.","Calculate .5 - 1.25"},
                {"Is 65.9 greater  than 65.11?","65.9 > 65.11"},
                {"Is −3 less\tthan or\u00a0 equal  to −2?","-3 <= -2"},
                {"What is √64 ÷ 0.125 + 1.11 and is it bigger\u202f than 65.9?","√64 / 0.125 + 1.11 > 65.9"},
                {"Is 1/3 not  equal to 0.3?","1/3 != 0.3"},
                {"Is −3 ≥ −4?","-3 ≥ -4"},{"Is 2^3<=7?","2^3<=7"},
                {"What is √64 ÷ 0.125 + 1.11 and is it > 65.9?","√64 / 0.125 + 1.11 > 65.9"},
                {"Is\u00a02.5 × 4\u202f≠\u202f10?","2.5 * 4 != 10"},
                {"What’s 1/3 and is it = 0.333?","1/3 = 0.333"},{"Is 2/0 > 4?","2/0 > 4"}}){
            AssistantCalculator.DirectReceipt reference=AssistantCalculator.directQuestion(pair[1]);
            AssistantCalculator.DirectReceipt wrapped=AssistantCalculator.directQuestion(pair[0]);
            if(reference==null||wrapped==null||!AssistantCalculator.looksDirect(pair[0])||reference.verified!=wrapped.verified)
                throw new AssertionError("Direct calculator route changed: "+pair[0]);
            equal(reference.answer,wrapped.answer);
            rejects(pair[0]); // Direct-question syntax stays outside the strict expression tool.
            AssistantCalculator.Receipt tool=AssistantCalculator.evaluate(
                "```asterion_calculation\nexpression|"+pair[0]+"\n```");
            if(tool==null||tool.ok())throw new AssertionError("Question accepted as a tool expression");
        }
        for(String other:new String[]{"−42","3-4","−3-4","2026−12−05","01−23−45−67−89","123−456−7890",
                "Is 2026-12-05 less  than 2026-12-04?","Is 0 lower\tthan 01-23-45-67-89?",
                "Is 2 greaterthan 1?","Is 1 less\nthan 2?",
                "Is 2026-12-04 < 2026-12-05?","Is 1 = 123-456-7890?",
                "What is 04/12/2026 and is it > 0?","Is 2 < 3 < 4?","Is 2less than3?",
                "Is 2 = 2 in the document?","Is 2 > 3?\nCheck the file"})
            if(AssistantCalculator.looksDirect(other)||AssistantCalculator.directQuestion(other)!=null)
                throw new AssertionError("Unrelated question entered arithmetic: "+other);
    }
    private static void copiedSpacing(char space){
        String question="What’s √64 ÷ 0.125 + 1.11 and is it bigger than 65.9?";
        AssistantCalculator.DirectReceipt plain=AssistantCalculator.directQuestion(question);
        if(plain==null||!plain.verified||!plain.answer.contains("No. 65.11 < 65.9"))
            throw new AssertionError("Plain comparison failed");
        for(String copy:new String[]{question.replace("?",space+"?"),question.replace(' ',space),
                question.replace(" and",","+space+"and")}){
            AssistantCalculator.DirectReceipt direct=AssistantCalculator.directQuestion(copy);
            if(!AssistantCalculator.looksDirect(copy)||direct==null||!direct.verified)
                throw new AssertionError("Missed copied calculation U+"+Integer.toHexString(space)+": "+copy);
            equal(plain.answer,direct.answer);
        }
        AssistantCalculator.DirectReceipt relation=AssistantCalculator.directQuestion("65.11"+space+"<"+space+"65.9"+space+"?");
        if(relation==null||!relation.verified||!relation.answer.contains("Yes. 65.11 < 65.9"))
            throw new AssertionError("Copied comparison failed");
        String expression="72"+space+"/"+space+"(90/60)";
        equal("48",AssistantCalculator.calculate(expression));
        receiptAccuracy(expression,"48",true);
        // Whitespace between digits must never be stripped to invent a number.
        rejects("1"+space+"234+5");
        rejects("1."+space+"5+1");
        for(String date:new String[]{"04 / 12 / 2026","2026 / 12 / 04"})
            if(AssistantCalculator.looksDirect(date.replace(' ',space)))throw new AssertionError("Mistook a date for division");
        for(String request:new String[]{"Calculate 12 / 3 / 2","7200 / 60 / 60"}){
            AssistantCalculator.DirectReceipt division=AssistantCalculator.directQuestion(request.replace(' ',space));
            if(division==null||!division.verified||!division.answer.contains("**2**"))
                throw new AssertionError("Division rejected: "+request);
        }
    }
    private static void comparisonTruth(String left,String right,String actual,String... trueOperators){
        for(String op:new String[]{"<","<=","≤",">",">=","≥","=","==","!=","≠"}){
            String question="Is "+left+op+right+"?";
            AssistantCalculator.DirectReceipt result=AssistantCalculator.directQuestion(question);
            String verdict=(java.util.Arrays.asList(trueOperators).contains(op)?"Yes. ":"No. ")+actual+".";
            if(result==null||!result.verified||!result.answer.contains("\n\n"+verdict+"\n\n"))
                throw new AssertionError(question+" Expected "+verdict);
        }
    }
    private static void receiptAccuracy(String expression,String expected,boolean exact){
        String request="```asterion_calculation\nexpression|"+expression+"\n```";
        AssistantCalculator.Receipt receipt=AssistantCalculator.evaluate(request);
        if(receipt==null||!receipt.ok())throw new AssertionError("Failed calculation: "+expression);
        equal(expected,receipt.value);
        String reference=receipt.reference();
        if(!reference.contains(expression+(exact?" = ":" ≈ ")+expected)
                ||reference.contains("Use this exact arithmetic result")!=exact
                ||!reference.contains("No additional calculator execution"))
            throw new AssertionError("Misleading calculator reference: "+reference);
        String rendered=receipt.render();
        if(!rendered.contains(expected)||rendered.contains("approximately")!=(!exact))
            throw new AssertionError("Misleading calculator result: "+rendered);
        equal(request+rendered,AssistantCalculator.attachResult(request));
    }
    private static void literalPrecision(){
        String base="1"+"0".repeat(34),next="1"+"0".repeat(33)+"1";
        receiptAccuracy(next+"-"+base,"1",true);
        receiptAccuracy("-"+next+"+"+base,"-1",true);
        receiptAccuracy("9".repeat(64)+"%10","9",true);
        receiptAccuracy("1/(1."+"0".repeat(33)+"1-1)",base,true);
        String zeros="0".repeat(19);
        receiptAccuracy("sqrt(1"+zeros+"2"+zeros+"1)","1"+zeros+"1",true);
        AssistantCalculator.DirectReceipt direct=AssistantCalculator.directQuestion(next+"-"+base+" > 0");
        if(direct==null||!direct.verified||!direct.answer.contains("Yes. 1 > 0"))
            throw new AssertionError("Premature rounding lost a positive difference");
        // Retain the 34-significant-digit, half-even result policy and bounds.
        String fraction="1."+"0".repeat(32);
        receiptAccuracy(fraction+"15",fraction+"2",false);
        receiptAccuracy(fraction+"25",fraction+"2",false);
        receiptAccuracy("-"+next,"-"+base,false);
        rejects("9".repeat(65)+"%10");
    }
    private static void signedSubtractions(){
        // Compute in integer cents: two question forms can agree on the same wrong answer.
        int[] cents={-75,0,125,6511,6590};
        for(int a:cents)for(int b:cents){
            String expression=BigDecimal.valueOf(a,2).toPlainString()+"-"+BigDecimal.valueOf(b,2).toPlainString();
            String expected=BigDecimal.valueOf(a-b,2).stripTrailingZeros().toPlainString();
            AssistantCalculator.DirectReceipt result=AssistantCalculator.directQuestion(expression.replace('-','−'));
            if(result==null||!result.verified)throw new AssertionError("Unverified subtraction: "+expression);
            equal("**"+expected+"**\n\nLocal calculator: "+expression+" = "+expected+".",result.answer);
        }
    }
    private static void zeroMagnitude(){
        receiptAccuracy("0.00000000000^100","0",true);
        receiptAccuracy("(1.00000000000-1.00000000000)^100+1","1",true);
        receiptAccuracy("((-0.00000000000)^100)^100","0",true);
        rejects("0.00000000000^-100");
        rejects("0.00000000001^100"); // Nonzero, outside the magnitude limit.
        rejects("10000000000^100");
    }
    private static void superscriptBoundaries(){
        for(String question:new String[]{"2²³ = 8388608","Is 2³² equal to 4294967296?",
                "(-2)²³ = -8388608","2² × 2³ = 32","2^3^2 = 512","2^3² = 512"}){
            AssistantCalculator.DirectReceipt receipt=AssistantCalculator.directQuestion(question);
            if(receipt==null||!receipt.verified||!receipt.answer.contains("Yes. "))
                throw new AssertionError("Power was misread: "+question);
        }
        for(String malformed:new String[]{"2²3","2³.0","2²²²"}){
            AssistantCalculator.DirectReceipt receipt=AssistantCalculator.directQuestion("Calculate "+malformed);
            if(receipt==null||receipt.verified||!receipt.answer.contains("No result was certified"))
                throw new AssertionError("Mixed or out-of-range power was certified: "+malformed);
        }
        AssistantCalculator.DirectReceipt sentence=AssistantCalculator.directQuestion("Calculate 2².");
        if(sentence==null||!sentence.verified||!sentence.answer.startsWith("**4**"))
            throw new AssertionError("An existing sentence-final square stopped working");
        if(AssistantCalculator.looksDirect("2⁴ = 16"))throw new AssertionError("Unsupported superscript admitted");
    }
    public static void main(String[] args){
        superscriptBoundaries();
        literalPrecision();
        zeroMagnitude();
        equal("0.3",AssistantCalculator.calculate("0.1+0.2"));
        equal("48",AssistantCalculator.calculate("72/(90/60)"));
        equal("19",AssistantCalculator.calculate("3+4*4"));
        equal("28",AssistantCalculator.calculate("(3+4)*4"));
        equal("-4",AssistantCalculator.calculate("-2^2"));
        equal("0.125",AssistantCalculator.calculate("2^-3"));
        equal("512",AssistantCalculator.calculate("2^3^2"));
        signedSubtractions();
        rejectsExponent("(-2)^(1-0.1^40)");
        rejectsExponent("2^1."+"0".repeat(33)+"1");
        rejectsExponent("2^(1/3+0."+"6".repeat(33)+"7)");
        rejectsExponent("2^(sqrt(2)+0.585786437626904951198311275790302)");
        rejectsExponent("2^(100+0.1^40)");
        rejectsExponent("2^(-100-0.1^40)");
        rejectsExponent("(1/3)^(2+0.1^40)");
        rejectsExponent("2^3^(1+0.1^40)");
        rejectsExponent("2^1.5");
        equal("1",AssistantCalculator.calculate("(-1)^-100"));
        equal("1",AssistantCalculator.calculate("(-1)^100"));
        equal("-0.125",AssistantCalculator.calculate("(-2)^-3.00"));
        equal("4",AssistantCalculator.calculate("2^sqrt(4)"));
        receiptAccuracy("(2/3*3)^2","4",false); // A rounded base is allowed.
        equal("1",AssistantCalculator.calculate("7%3"));
        rejects("1/0");rejects("2^101");rejects("2.0.1");rejects("Math.sqrt(4)");
        rejects("(".repeat(25)+"1"+")".repeat(25));rejects("3 4");
        String fence="```";
        String request=fence+"asterion_calculation\nexpression|72/(90/60)\n"+fence;
        if(!AssistantCalculator.attachResult(request).contains("Local calculator result:** 48"))throw new AssertionError();
        AssistantCalculator.Receipt receipt=AssistantCalculator.evaluate(request);
        if(receipt==null||!receipt.ok()||!receipt.reference().contains("72/(90/60) = 48"))throw new AssertionError();
        receiptAccuracy("1/3","0."+"3".repeat(34),false);
        receiptAccuracy("sqrt(2)","1.414213562373095048801688724209698",false);
        receiptAccuracy("-(2/3)*3","-2",false); // Rounded intermediate, integer-looking result.
        receiptAccuracy("-sqrt(4)","-2",true);
        receiptAccuracy("1."+"0".repeat(33)+"1","1",false);
        receiptAccuracy("2^-3","0.125",true);
        receiptAccuracy("√64/0.125+1.11","65.11",true);
        AssistantCalculator.Receipt invalid=AssistantCalculator.evaluate(fence+"asterion_calculation\nexpression|1/0\n"+fence);
        if(invalid==null||invalid.ok())throw new AssertionError();
        try{invalid.reference();throw new AssertionError("invalid result admitted");}catch(IllegalStateException expected){}
        if(AssistantCalculator.evaluate("ordinary answer")!=null)throw new AssertionError();
        equal("ordinary answer",AssistantCalculator.attachResult("ordinary answer"));
        equal("65.11",AssistantCalculator.calculate("√64/0.125+1.11"));
        equal("7",AssistantCalculator.calculate("sqrt(49)"));
        equal("10",AssistantCalculator.calculate("√(36)+4"));
        equal("2",AssistantCalculator.calculate("√√16"));
        rejects("sqrt(-4)");rejects("sqrt 4");rejects("√".repeat(25)+"4");
        AssistantCalculator.DirectReceipt audit=AssistantCalculator.directQuestion("What's √64/0.125+1.11 and is it bigger than 65.9?");
        if(audit==null||!audit.verified||!audit.answer.contains("No. 65.11 < 65.9"))throw new AssertionError("Owner arithmetic regression");
        AssistantCalculator.DirectReceipt comma=AssistantCalculator.directQuestion("What is 1/3, and is it = 0.333?");
        if(comma==null||comma.verified||!comma.answer.contains("not certified"))
            throw new AssertionError("Clause comma lost a rounded comparison");
        for(String excluded:new String[]{"What is 65,11, and is it < 65.9?","What is 1,000, and is it > 99?",
                "What is 42,, and is it > 1?","What is 2026-12-05, and is it > 2000?",
                "What is 2026-12-05., and is it > 2000?"})
            if(AssistantCalculator.looksDirect(excluded))throw new AssertionError("Unexpected comma parsing: "+excluded);
        comparisonBoundaries();
        sentencePeriods();
        symbolicQuestions();
        copiedSpacing('\u202f');
        copiedSpacing('\u00a0');
        comparisonTruth("65.11","65.9","65.11 < 65.9","<","<=","≤","!=","≠");
        comparisonTruth("−65.11","−65.9","-65.11 > -65.9",">",">=","≥","!=","≠");
        comparisonTruth("65.110","65.11","65.11 = 65.11","=","==","<=","≤",">=","≥");
        // A double would collapse each distinct pair to one integer, infinity or zero.
        comparisonTruth("2^53+1","2^53","9007199254740993 > 9007199254740992",">",">=","≥","!=","≠");
        comparisonTruth("100000^100","10000^100","100E+498 > 10E+399",">",">=","≥","!=","≠");
        comparisonTruth("100000^-100","10000^-100","10E-501 < 100E-402","<","<=","≤","!=","≠");
        AssistantCalculator.DirectReceipt compare=AssistantCalculator.directQuestion("Is 2^3 greater than or equal to 8?");
        if(compare==null||!compare.verified||!compare.answer.contains("Yes. 8 = 8"))throw new AssertionError("Comparison");
        compare=AssistantCalculator.directQuestion("2.5 × 4 ≥ 11");
        if(compare==null||!compare.verified||!compare.answer.contains("No. 10 < 11"))throw new AssertionError("Symbol comparison");
        compare=AssistantCalculator.directQuestion("What is 1/3 and is it equal to 0.3333333333333333333333333333333333?");
        if(compare==null||compare.verified||!compare.answer.contains("not certified"))throw new AssertionError("Rounded comparison cannot be certified");
        String minusThird="-0."+"3".repeat(34);
        for(String[] pair:new String[][]{
                {"Is −1/3 < −0.3?",minusThird+" (rounded) and -0.3 (exact)"},
                {"Is −0.3 > −1/3?","-0.3 (exact) and "+minusThird+" (rounded)"},
                {"Is −1/3 ≠ 2/3?",minusThird+" (rounded) and 0."+"6".repeat(33)+"7 (rounded)"},
                {"Is (1 + 0.1^40) - 1 = 0?","0 (rounded) and 0 (exact)"},
                {"Is 2/3 × 3 = 2?","2 (rounded) and 2 (exact)"},
                {"Is 2 = 2/3 × 3?","2 (exact) and 2 (rounded)"},
                {"Is 2/3 × 3 = 2/3 × 3?","2 (rounded) and 2 (rounded)"},
                {"What is 1 + 0.1^40 and is it > 1?","1 (rounded) and 1 (exact)"}}){
            compare=AssistantCalculator.directQuestion(pair[0]);
            if(compare==null||compare.verified)throw new AssertionError("Uncertain comparison: "+pair[0]);
            equal("Local calculator: "+pair[1]+". An exact comparison is not certified.",compare.answer);
        }
        compare=AssistantCalculator.directQuestion("Calculate sqrt(2)");
        if(compare==null||compare.verified||!compare.answer.contains("approximately"))throw new AssertionError("Irrational root approximation");
        compare=AssistantCalculator.directQuestion("Calculate 2/0");
        if(compare==null||compare.verified||!compare.answer.contains("No result was certified"))throw new AssertionError("Invalid arithmetic must not reach model");
        for(String ordinary:new String[]{"2026-12-04","04/12/2026","42","123-456-7890","Explain 2+2 in the document","Write code for sqrt(64)","What app are you in?","Calculate the size of the file 2+2","2+2\nand explain the PDF"})
            if(AssistantCalculator.looksDirect(ordinary)||AssistantCalculator.directQuestion(ordinary)!=null)
                throw new AssertionError("Unexpected fast path: "+ordinary);
        System.out.println("Native calculator behavior passed");
    }
}
