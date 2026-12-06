package com.asterion.control;

public final class ScreenGesturePolicyTest {
    private static int assertions;
    private static void check(boolean value){
        assertions++;
        if(!value)throw new AssertionError("Native screen geometry assertion "+assertions+" failed");
    }
    private static void invalid(double x,int source,int destination){
        try{
            ScreenGesturePolicy.coordinate(x,source,destination);
            throw new AssertionError("Invalid coordinate accepted");
        }catch(IllegalArgumentException expected){assertions++;}
    }
    public static void main(String[] args){
        check(ScreenGesturePolicy.compatible(900,1950,900,1950,1440,3120,1440,3120));
        check(!ScreenGesturePolicy.compatible(1950,900,900,1950,1440,3120,1440,3120));
        check(!ScreenGesturePolicy.compatible(900,1950,900,1950,1440,3120,3120,1440));
        check(!ScreenGesturePolicy.compatible(900,1950,900,1950,1440,2500,1440,3120));
        check(!ScreenGesturePolicy.compatible(0,1950,0,1950,1440,3120,1440,3120));
        check(!ScreenGesturePolicy.compatible(900,1950,900,1950,0,0,0,0));
        check(ScreenGesturePolicy.coordinate(0,1440,1440)==0);
        check(ScreenGesturePolicy.coordinate(1439,1440,1440)==1439);
        check(Math.abs(ScreenGesturePolicy.coordinate(450,900,1440)-720.3f)<.001f);
        check(ScreenGesturePolicy.coordinate(899.9,900,1440)<=1439);
        check(ScreenGesturePolicy.coordinate(0,1440,900)==0);
        invalid(-1,900,1440);
        invalid(900,900,1440);
        invalid(Double.NaN,900,1440);
        invalid(Double.POSITIVE_INFINITY,900,1440);
        invalid(0,0,1440);
        invalid(0,900,0);
        System.out.println("ScreenGesturePolicy: "+assertions+" assertions passed");
    }
}
