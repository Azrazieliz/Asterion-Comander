package com.asterion.control;

import java.math.BigDecimal;
import java.math.MathContext;
import java.math.RoundingMode;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** A pure, bounded local arithmetic tool. Model text is only data, never code. */
final class AssistantCalculator {
    static final String FENCE="asterion_calculation";
    static final String GUIDANCE="When actual arithmetic is needed, request the local calculator by one complete fenced asterion_calculation block containing exactly expression|EXPRESSION. Use decimal numbers, parentheses, + - * / % and ^ with integer exponent from -100 to 100, and sqrt(EXPRESSION) or √NUMBER. Do not invent the computed value; the local tool will return its actual result for a bounded follow-up reasoning pass.";
    private static final MathContext MC=new MathContext(34,RoundingMode.HALF_EVEN);
    private final String input;
    private int index,depth,operations,roundings;
    private static String normalizeSpaces(String text){
        // Copied text often uses no-break spaces around operators or before
        // French punctuation. Preserve token boundaries; never join digits.
        return text.replace('\u00a0',' ').replace('\u202f',' ');
    }
    private AssistantCalculator(String input){
        if(input==null||input.length()>512)throw new IllegalArgumentException("invalid_expression_length");
        this.input=normalizeSpaces(input);
        if(this.input.isBlank())throw new IllegalArgumentException("invalid_expression_length");
    }
    private static final class NumberResult {
        final BigDecimal number;
        final boolean exact;
        NumberResult(BigDecimal number,boolean exact){this.number=number;this.exact=exact;}
        String text(){return format(number);}
        String qualifiedText(){return text()+(exact?" (exact)":" (rounded)");}
    }
    static String calculate(String expression){return number(expression).text();}
    private static NumberResult number(String expression){
        AssistantCalculator p=new AssistantCalculator(expression);
        BigDecimal value=p.expression();
        p.space();
        if(p.index!=p.input.length())throw new IllegalArgumentException("unexpected_calculator_token");
        value=p.round(value); // A literal on its own still follows the result precision.
        return new NumberResult(value.stripTrailingZeros(),p.roundings==0);
    }
    private static String format(BigDecimal value){
        value=value.stripTrailingZeros();
        if(value.signum()==0)return "0";
        int magnitude=value.precision()-value.scale()-1;
        return magnitude>120||magnitude<-100?value.toEngineeringString():value.toPlainString();
    }
    private BigDecimal round(BigDecimal value){
        BigDecimal rounded=bounded(value.round(MC));
        if(value.compareTo(rounded)!=0)roundings++;
        return rounded;
    }
    private BigDecimal divide(BigDecimal a,BigDecimal b){
        if(b.signum()==0)throw new ArithmeticException("division_by_zero");
        try{return round(a.divide(b));}
        catch(ArithmeticException rounded){
            roundings++;return bounded(a.divide(b,MC));
        }
    }
    private BigDecimal squareRoot(BigDecimal value){
        count();
        BigDecimal result=bounded(value.sqrt(MC));
        if(result.multiply(result).compareTo(value)!=0)roundings++;
        return result;
    }
    private static BigDecimal bounded(BigDecimal x){
        // Zero's scale is formatting, not magnitude. Powers can amplify that
        // scale even when the value is still exactly zero.
        if(x.signum()==0)return BigDecimal.ZERO;
        if(Math.abs((long)x.precision()-x.scale())>1000)throw new ArithmeticException("calculation_magnitude_limit");
        return x;
    }
    private void count(){if(++operations>128)throw new IllegalArgumentException("calculation_operation_limit");}
    private void space(){while(index<input.length()&&(input.charAt(index)==' '||input.charAt(index)=='\t'))index++;}
    private boolean take(char c){space();if(index<input.length()&&input.charAt(index)==c){index++;return true;}return false;}
    private BigDecimal expression(){
        BigDecimal x=term();
        while(true){
            if(take('+')){count();x=round(x.add(term()));}
            else if(take('-')){count();x=round(x.subtract(term()));}
            else return x;
        }
    }
    private BigDecimal term(){
        BigDecimal x=unary();
        while(true){
            if(take('*')){count();x=round(x.multiply(unary()));}
            else if(take('/')){count();x=divide(x,unary());}
            else if(take('%')){count();x=round(x.remainder(unary()));}
            else return x;
        }
    }
    private BigDecimal unary(){
        if(++depth>24)throw new IllegalArgumentException("calculation_depth_limit");
        try{
            if(take('+')){count();return unary();}
            if(take('-')){count();return unary().negate();}
            BigDecimal x=atom();
            if(take('^')){
                count();
                // A fraction can round to an integer, even at the power limits.
                // Only rounding within this exponent invalidates it, not in the base.
                int before=roundings;
                BigDecimal exponent=unary();
                if(roundings!=before)throw new ArithmeticException("calculation_inexact_exponent");
                int power=exponent.intValueExact();
                if(power<-100||power>100)throw new ArithmeticException("calculation_power_limit");
                x=power<0?divide(BigDecimal.ONE,x.pow(-power)):round(x.pow(power));
            }
            return x;
        }finally{depth--;}
    }
    private BigDecimal atom(){
        space();
        if(take('√')){
            if(++depth>24)throw new IllegalArgumentException("calculation_depth_limit");
            try{return squareRoot(atom());}finally{depth--;}
        }
        if(input.regionMatches(true,index,"sqrt",0,4)){
            index+=4;
            if(!take('('))throw new IllegalArgumentException("sqrt_requires_parentheses");
            BigDecimal x=expression();
            if(!take(')'))throw new IllegalArgumentException("missing_closing_parenthesis");
            return squareRoot(x);
        }
        if(take('(')){
            BigDecimal x=expression();
            if(!take(')'))throw new IllegalArgumentException("missing_closing_parenthesis");
            return x;
        }
        space();int start=index,digits=0;boolean point=false;
        while(index<input.length()){
            char c=input.charAt(index);
            if(c>='0'&&c<='9'){digits++;index++;}
            else if(c=='.'&&!point){point=true;index++;}
            else break;
        }
        if(digits==0||digits>64)throw new IllegalArgumentException("invalid_decimal");
        // Round arithmetic results, not their signed inputs. A discarded low
        // digit may be the entire result of subtraction or remainder.
        return bounded(new BigDecimal(input.substring(start,index)));
    }

    // Admit only an unambiguous standalone mathematical request. Never extract
    // an expression from a larger document, coding, action or research prompt.
    // Allow copied spacing between comparison words without rewriting either operand.
    private static final Pattern WORD_GAP=Pattern.compile("[ \\t]+");
    private static final String RELATION="greater than or equal to|less than or equal to|bigger than or equal to|smaller than or equal to|greater than|bigger than|larger than|more than|less than|smaller than|lower than|at least|at most|equal to|the same as|not equal to"
        .replace(" ",WORD_GAP.pattern());
    private static final Pattern ASK=Pattern.compile("(?i)^(?:what(?:'s| is)|(calculate|compute|evaluate))\\s+(.+)$");
    // A comparison alone does not make a date or phone number arithmetic.
    // Match whole operands with consistent separators; keep 12/3/2 and
    // 7200/60/60 available, and don't try to interpret the calendar order.
    private static String shortDate(String sep,boolean padded){
        String zero=padded?"0":"0?";
        String day="(?:"+zero+"[1-9]|[12]\\d|3[01])",month="(?:"+zero+"[1-9]|1[0-2])";
        return "(?:"+day+sep+month+"|"+month+sep+day+")"+sep+"\\d{2}";
    }
    private static String dateShapes(String sep){
        return "\\d{4}"+sep+"(?:0?[1-9]|1[0-2])"+sep+"\\d{1,2}"+
            "|\\d{1,2}"+sep+"\\d{1,2}"+sep+"\\d{4}"+
            "|"+shortDate(sep,true);
    }
    private static final Pattern DATE_OR_PHONE=Pattern.compile(dateShapes("-")+"|"+dateShapes("\\s*/\\s*")+
        "|(?:\\+?1-)?\\d{3}-\\d{3}-\\d{4}|(?:\\d{2}-){4}\\d{2}");
    // Two unpadded short dates can reverse chronological order when divided.
    // Require both shapes so a single chain like 1/2/25 = 0.02 still works.
    private static final Pattern SHORT_DATE=Pattern.compile(shortDate("-",false)+"|"+shortDate("\\s*/\\s*",false));
    private static final String SYMBOL=">=|<=|==|!=|≥|≤|≠|>|<|=";
    // Both question forms accept the same symbols as a bare comparison.
    // Worded relations still need whitespace on both sides.
    private static final String QUESTION_RELATION="(\\s+(?:"+RELATION+")\\s+|\\s*(?:"+SYMBOL+")\\s*)";
    // Allow one clause comma after a digit or ')', not inside numbers or after other punctuation.
    private static final Pattern AND_COMPARE=Pattern.compile("(?i)^(.+?)(?:(?<=[0-9)]),)?\\s+and\\s+is\\s+it"+QUESTION_RELATION+"(.+)$");
    private static final Pattern IS_COMPARE=Pattern.compile("(?i)^is\\s+(.+?)"+QUESTION_RELATION+"(.+)$");
    private static final Pattern SYMBOL_COMPARE=Pattern.compile("^(.+?)\\s*("+SYMBOL+")\\s*(.+)$");
    private static final class DirectInput {
        final String left,right,relation;
        DirectInput(String left,String right,String relation){this.left=left;this.right=right;this.relation=relation;}
    }
    static final class DirectReceipt {
        final String answer;
        final boolean verified;
        DirectReceipt(String answer,boolean verified){this.answer=answer;this.verified=verified;}
    }
    private static String normalized(String s){
        String text=normalizeSpaces(s).replace('×','*').replace('÷','/').replace('−','-').replace('’','\'').strip();
        if(text.indexOf('²')<0&&text.indexOf('³')<0)return text;
        // A run of raised digits is one exponent, not chained powers. Never
        // fold an adjacent baseline digit into it: 2²³ is 2^23, but 2²3 is not.
        StringBuilder out=new StringBuilder(text.length());
        boolean raised=false;
        for(int i=0;i<text.length();i++){
            char c=text.charAt(i);
            if(c=='²'||c=='³'){
                if(!raised)out.append('^');
                out.append(c=='²'?'2':'3');
                raised=true;
            }else{
                // A final sentence period is not another digit of the exponent.
                if(raised&&(Character.isDigit(c)||(c=='.'&&i+1<text.length())))out.append(' ');
                out.append(c);
                raised=false;
            }
        }
        return out.toString();
    }
    private static boolean expressionShape(String expression){
        if(expression==null||expression.isBlank()||expression.length()>512)return false;
        String cleaned=expression.replaceAll("(?i)sqrt(?=\\s*\\()","");
        return cleaned.matches("[0-9.()+*/%^√\\- \\t]+")&&cleaned.matches("(?s).*[0-9].*");
    }
    // Check the original operator: normalization also turns U+2212 into '-'.
    // A single mathematical subtraction is distinct from a sign or hyphenated ID.
    private static final String SIGNED_DECIMAL="[-−]?\\s*(?:\\d+(?:\\.\\d*)?|\\.\\d+)";
    private static final Pattern BARE_MINUS=Pattern.compile(SIGNED_DECIMAL+"\\s*−\\s*"+SIGNED_DECIMAL+"(?:\\.|\\s*\\?)?");
    private static String relation(String phrase){
        String p=WORD_GAP.matcher(phrase.strip().toLowerCase(java.util.Locale.ROOT)).replaceAll(" ");
        if(p.equals(">=")||p.equals("≥")||p.equals("at least")||p.contains("than or equal to")&&(p.startsWith("greater")||p.startsWith("bigger")))return ">=";
        if(p.equals("<=")||p.equals("≤")||p.equals("at most")||p.contains("than or equal to")&&(p.startsWith("less")||p.startsWith("smaller")))return "<=";
        if(p.equals(">")||p.equals("greater than")||p.equals("bigger than")||p.equals("larger than")||p.equals("more than"))return ">";
        if(p.equals("<")||p.equals("less than")||p.equals("smaller than")||p.equals("lower than"))return "<";
        if(p.equals("!=")||p.equals("≠")||p.equals("not equal to"))return "!=";
        return "=";
    }
    private static DirectInput directInput(String raw){
        if(raw==null||raw.length()>640||raw.indexOf('\n')>=0||raw.indexOf('\r')>=0)return null;
        String text=normalized(raw);
        if(text.endsWith("?"))text=text.substring(0,text.length()-1).strip();
        else if(text.endsWith(".")&&text.length()>1){
            // Handle a single sentence stop before checking for dates and
            // phone numbers. Don't turn malformed "2.." into a valid "2.".
            char previous=text.charAt(text.length()-2);
            if((previous>='0'&&previous<='9')||previous==')')text=text.substring(0,text.length()-1);
        }
        Matcher ask=ASK.matcher(text);
        boolean explicitlyAsked=ask.matches();
        boolean arithmeticVerb=explicitlyAsked&&ask.group(1)!=null;
        String body=explicitlyAsked?ask.group(2).strip():text;
        Matcher cmp=AND_COMPARE.matcher(body);
        if(!cmp.matches())cmp=IS_COMPARE.matcher(body);
        if(!cmp.matches())cmp=SYMBOL_COMPARE.matcher(body);
        if(cmp.matches()){
            String left=cmp.group(1).strip(),right=cmp.group(3).strip();
            if(!arithmeticVerb&&(DATE_OR_PHONE.matcher(left).matches()||DATE_OR_PHONE.matcher(right).matches()||
                (SHORT_DATE.matcher(left).matches()&&SHORT_DATE.matcher(right).matches())))return null;
            if(expressionShape(left)&&expressionShape(right))return new DirectInput(left,right,relation(cmp.group(2)));
            return null;
        }
        if(!expressionShape(body))return null;
        if(!arithmeticVerb&&DATE_OR_PHONE.matcher(body).matches())return null;
        // A date, plain number, or bare hyphenated phone-like string is not a
        // standalone calculation unless the owner explicitly asks to calculate.
        if(!explicitlyAsked){
            if(body.matches("\\d{1,4}[-/]\\d{1,2}[-/]\\d{1,4}"))return null;
            if(!body.matches("(?s).*[+*/%^√()].*")&&!BARE_MINUS.matcher(normalizeSpaces(raw).strip()).matches())return null;
        }
        return new DirectInput(body,"","");
    }
    static boolean looksDirect(String text){return directInput(text)!=null;}
    static DirectReceipt directQuestion(String text){
        DirectInput input=directInput(text);
        if(input==null)return null;
        try{
            NumberResult left=number(input.left);
            if(input.relation.isEmpty())return new DirectReceipt(
                "**"+left.text()+"**"+(left.exact?"":" (approximately)")+"\n\nLocal calculator: "+input.left+(left.exact?" = ":" ≈ ")+left.text()+".",left.exact);
            NumberResult right=number(input.right);
            if(!left.exact||!right.exact)return new DirectReceipt(
                "Local calculator: "+left.qualifiedText()+" and "+right.qualifiedText()+". An exact comparison is not certified.",false);
            int cmp=left.number.compareTo(right.number);
            boolean truth;
            switch(input.relation){
                case ">":truth=cmp>0;break;
                case ">=":truth=cmp>=0;break;
                case "<":truth=cmp<0;break;
                case "<=":truth=cmp<=0;break;
                case "!=":truth=cmp!=0;break;
                default:truth=cmp==0;
            }
            String actual=cmp<0?" < ":cmp>0?" > ":" = ";
            return new DirectReceipt("**"+left.text()+"**\n\n"+(truth?"Yes. ":"No. ")+left.text()+actual+right.text()+".\n\nVerified local calculation: "+input.left+" = "+left.text()+".",true);
        }catch(IllegalArgumentException|ArithmeticException invalid){
            return new DirectReceipt("The local calculator could not evaluate this expression within its supported arithmetic bounds. No result was certified.",false);
        }
    }
    static final class Receipt {
        final String expression,value,error;
        // Successful execution does not imply an exact result. Even an integer
        // can depend on a rounded intermediate, so keep the parser's verdict.
        private final boolean exact;
        private Receipt(String expression,NumberResult result){
            this.expression=expression;value=result.text();exact=result.exact;error="";
        }
        private Receipt(String error){
            expression="";value="";exact=false;this.error=error;
        }
        boolean ok(){return error.isEmpty();}
        String reference(){
            if(!ok())throw new IllegalStateException("calculator_result_not_verified");
            String result=exact
                ?"Verified local calculator execution: "+expression+" = "+value+
                    ". Use this exact arithmetic result when answering the original request. "
                :"Local calculator (rounded): "+expression+" ≈ "+value+
                    ". Report this as an approximation; do not certify a comparison from it. ";
            return result+"No additional calculator execution is authorized in this reasoning pass.";
        }
        String render(){
            return ok()?"\n\n**Local calculator result:** "+value+(exact?"":" (approximately)")+"\n":
                "\n\nLocal calculator: "+error+".";
        }
    }
    static Receipt evaluate(String response){
        String body=AssistantStructured.singleBlock(response,FENCE);
        if(body==null)return null;
        String line=body.strip();
        if(!line.startsWith("expression|")||line.indexOf('\n')>=0||line.indexOf('\r')>=0)
            return new Receipt("invalid expression request; no result");
        String expression=line.substring("expression|".length()).strip();
        try{return new Receipt(expression,number(expression));}
        catch(IllegalArgumentException|ArithmeticException invalid){
            return new Receipt("expression could not be evaluated within its supported arithmetic bounds");
        }
    }
    static String attachResult(String response){
        Receipt receipt=evaluate(response);
        return receipt==null?response:response+receipt.render();
    }
}
