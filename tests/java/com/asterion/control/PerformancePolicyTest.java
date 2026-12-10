package com.asterion.control;
public final class PerformancePolicyTest {
  private static int assertions;
  private static void require(boolean value,String label){
    assertions++;if(!value)throw new AssertionError(label);
  }
  private static PerformancePolicy.Budget step(PerformancePolicy.Governor g,String mode,int thermal,boolean mem,boolean low,long generation,double cost){
    return g.update(mode,thermal,true,mem,low,generation,cost);
  }
  public static void main(String[] args){
    PerformancePolicy.Governor g=new PerformancePolicy.Governor();
    PerformancePolicy.Budget b=step(g,"automatic",0,false,false,1,Double.NaN);
    require(b.interval==65&&b.quality==62,"normal unpressured budget");
    b=step(g,"quiet",2,false,false,1,Double.NaN);
    require(b.interval==800&&b.quality==45&&b.observation==16000,"pressure does not accelerate quiet mode");
    b=step(g,"full",3,false,false,1,Double.NaN);
    require(b.interval==950&&b.quality==43,"severe thermal overrides full");
    require(step(g,"full",0,false,false,1,Double.NaN).interval==950,"recovery sample 1");
    require(g.update("full",-1,false,false,false,1,Double.NaN).interval==950,"missing sample not recovery");
    require(step(g,"full",0,false,false,1,Double.NaN).interval==950,"recovery sample after missing 1");
    require(step(g,"full",0,false,false,1,Double.NaN).interval==950,"recovery sample 2");
    for(int repeat=0;repeat<20;repeat++)
      require(g.update("full",0,true,false,false,1,Double.NaN,false).interval==950,
        "repeated forced mode change cannot count as new recovery evidence");
    require(step(g,"full",0,false,false,1,Double.NaN).interval==65,"recovery sample 3");
    require(step(g,"full",0,true,false,1,Double.NaN).interval==440,"memory pressure immediate");
    g=new PerformancePolicy.Governor();
    b=step(g,"automatic",0,false,true,1,Double.NaN);
    require(b.interval==400&&b.quality==52,"battery constraint automatic");
    b=step(g,"full",0,false,true,1,200);
    require(b.interval==500,"real encode cost adjusts even full");
    b=step(g,"full",0,false,true,2,Double.NaN);
    require(b.interval==65,"new capture session clears cost");
    PerformancePolicy.Measurement m=PerformancePolicy.measure(true,true,2,2,5000,50,1000);
    require(m.available&&m.fps==10&&m.meanEncodeMs==20&&m.encodeDutyPercent==20,"actual measured window");
    require(!PerformancePolicy.measure(true,true,2,1,5000,50,1000).available,"mixed generation rejected");
    require(!PerformancePolicy.measure(true,false,2,2,5000,50,1000).available,"inactive baseline rejected");
    require(!PerformancePolicy.measure(true,true,2,2,500,50,1000).available,"short measurement rejected");
    require(!PerformancePolicy.measure(true,true,2,2,5000,-1,1000).available,"counter reset rejected");
    m=PerformancePolicy.measure(true,true,2,2,5000,0,0);
    require(m.available&&m.fps==0&&Double.isNaN(m.meanEncodeMs),"valid zero-frame window");
    long start=1000000,until=start+PerformancePolicy.BOOST_MS;
    require(PerformancePolicy.boostActive(start,until,start),"temporary boost begins");
    require(!PerformancePolicy.boostActive(start,until,start-1),"rollback cannot extend");
    require(!PerformancePolicy.boostActive(start,until,until),"exact expiry");
    require(!PerformancePolicy.boostActive(start,until+1,start),"unbounded boost rejected");
    System.out.println("Performance workload policy: "+assertions+" assertions passed");
  }
}
