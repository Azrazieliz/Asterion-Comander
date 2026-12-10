package com.asterion.control;
public final class TargetedInputPolicyTest {
    private static int n;
    static void expect(boolean expected,boolean actual){n++;if(expected!=actual)throw new AssertionError("case "+n);}
    public static void main(String[] args){
        String pkg="com.example.fixture",signer="a".repeat(64),id=pkg+":id/open";
        expect(true,TargetedInputPolicy.valid(pkg,signer,42,1000,id,"Open"));
        expect(false,TargetedInputPolicy.valid(pkg,signer,42,1000,"com.other:id/open","Open"));
        expect(false,TargetedInputPolicy.valid(pkg,signer,0,1000,id,"Open"));
        expect(false,TargetedInputPolicy.valid(pkg,signer,42,1000,id," "));
        expect(false,TargetedInputPolicy.valid(pkg,signer+"+"+signer,42,1000,id,"Open"));
        expect(false,TargetedInputPolicy.valid(pkg,"b".repeat(64)+"+"+signer,42,1000,id,"Open"));
        expect(true,TargetedInputPolicy.identity(pkg,signer,42,1000,pkg,signer,42,1000));
        expect(false,TargetedInputPolicy.identity(pkg,signer,42,1000,pkg,signer,43,1000));
        expect(false,TargetedInputPolicy.identity(pkg,signer,42,1000,pkg,signer,42,1001));
        expect(false,TargetedInputPolicy.identity(pkg,signer,42,1000,pkg,"b".repeat(64),42,1000));
        for(int mask=0;mask<8;mask++)
            expect(mask==7,TargetedInputPolicy.node(pkg,4,id,"Open",pkg,4,id,"Open","",(mask&1)!=0,(mask&2)!=0,(mask&4)!=0,true));
        expect(false,TargetedInputPolicy.node(pkg,4,id,"Open",pkg,5,id,"Open","",true,true,true,true));
        expect(false,TargetedInputPolicy.node(pkg,4,id,"Open",pkg,4,id,"Open file","",true,true,true,true));
        expect(true,TargetedInputPolicy.node(pkg,4,id,"Open",pkg,4,id,"","Open",true,true,false,false));
        System.out.println("TargetedInputPolicy: "+n+" assertions passed");
    }
}
