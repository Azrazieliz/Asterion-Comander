package com.asterion.control;

/** Deterministic capture workload policy; no system clock or process changes. */
final class PerformancePolicy {
  static final long BOOST_MS=20*60*1000L;
  static final class Budget {
    final int interval,quality;
    final long observation;
    final String reason;
    Budget(int interval,int quality,long observation,String reason){
      this.interval=interval;this.quality=quality;this.observation=observation;this.reason=reason;
    }
  }
  static boolean boostActive(long started,long until,long now){
    return started>0&&until>started&&until-started<=BOOST_MS&&now>=started&&now<until;
  }
  static final class Governor {
    private int protection=0,clearSamples=0;
    private double meanCost=0;
    private long generation=Long.MIN_VALUE;
    Budget update(String mode,int thermal,boolean memoryKnown,boolean memoryPressure,boolean lowBattery,
                  long captureGeneration,double encodeMs){
      return update(mode,thermal,memoryKnown,memoryPressure,lowBattery,captureGeneration,encodeMs,true);
    }
    Budget update(String mode,int thermal,boolean memoryKnown,boolean memoryPressure,boolean lowBattery,
                  long captureGeneration,double encodeMs,boolean distinctSample){
      // Three consecutive lower-pressure samples are required to release a
      // thermal/memory restriction. Escalations are always immediate.
      int requested=thermal>=3?2:(thermal>=2||memoryPressure?1:0);
      if(requested>protection){protection=requested;clearSamples=0;}
      else if(requested==protection)clearSamples=0;
      else if(thermal<0||!memoryKnown)clearSamples=0;
      else if(distinctSample&&++clearSamples>=3){protection=requested;clearSamples=0;}
      if(generation!=captureGeneration){generation=captureGeneration;meanCost=0;}
      if(Double.isFinite(encodeMs)&&encodeMs>=0)
        meanCost=meanCost==0?encodeMs:0.65*meanCost+0.35*encodeMs;
      int interval=65,quality=62;long observation=3000;
      String reason="full".equals(mode)?"full_observation":"normal";
      if("foreground".equals(mode)){interval=430;quality=48;observation=11000;reason="prioritize_foreground_app";}
      else if("quiet".equals(mode)){interval=800;quality=45;observation=16000;reason="quiet_control";}
      else if("automatic".equals(mode)&&lowBattery){interval=400;quality=52;observation=9000;reason="low_battery";}
      // Combine ceilings; pressure must never accidentally SPEED UP quiet
      // mode (the former moderate-thermal override did exactly that).
      if(protection==2){
        interval=Math.max(interval,950);quality=Math.min(quality,43);
        observation=Math.max(observation,18000);reason="thermal_severe_or_recovery";
      }else if(protection==1){
        interval=Math.max(interval,440);quality=Math.min(quality,50);
        observation=Math.max(observation,9000);reason=memoryPressure?"memory_pressure":
          thermal>=2?"thermal_moderate":"pressure_recovery";
      }
      // Use observed encode cost, rather than a fixed theoretical FPS.
      // Target <=40% encode duty, capped to preserve a responsive preview.
      int adaptive=(int)Math.min(950,Math.ceil(meanCost*2.5/10)*10);
      if(adaptive>interval){interval=adaptive;reason=protection>0?reason+"_encode_load":"capture_encode_load";}
      return new Budget(interval,quality,observation,reason);
    }
  }
  static final class Measurement {
    final boolean available;
    final double fps,meanEncodeMs,encodeDutyPercent;
    Measurement(boolean available,double fps,double mean,double duty){
      this.available=available;this.fps=fps;this.meanEncodeMs=mean;this.encodeDutyPercent=duty;
    }
  }
  static Measurement measure(boolean active,boolean previousActive,long generation,long previousGeneration,
                             long elapsed,long frames,long encodeMillis){
    if(!active||!previousActive||generation!=previousGeneration||elapsed<1000||elapsed>30000||
       frames<0||encodeMillis<0||encodeMillis>elapsed+2000||(frames==0&&encodeMillis!=0))
      return new Measurement(false,Double.NaN,Double.NaN,Double.NaN);
    return new Measurement(true,frames*1000.0/elapsed,frames==0?Double.NaN:(double)encodeMillis/frames,
                           Math.min(100,encodeMillis*100.0/elapsed));
  }
}
