package com.asterion.control;

import android.content.Context;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import java.util.ArrayList;
import java.util.List;

/** A foreground-only choice from actual Android-connected route descriptors.
 * No global route switch, Bluetooth pairing, permissions or persistence. */
final class NativeVoiceDeviceRoute {
    private NativeVoiceDeviceRoute(){}
    record Pin(int id,int type,String address,boolean input,String label){
        boolean matches(AudioDeviceInfo actual){
            return actual!=null&&actual.getId()==id&&actual.getType()==type&&address.equals(java.util.Objects.toString(actual.getAddress(),""))&&(input?actual.isSource():actual.isSink());
        }
    }
    record Selection(Pin input,Pin output){
        static final Selection SYSTEM=new Selection(null,null);
        Selection with(boolean isInput,Pin pin){
            if(pin!=null&&pin.input()!=isInput)throw new IllegalArgumentException("Audio direction mismatch");
            return isInput?new Selection(pin,output):new Selection(input,pin);
        }
        Pin selected(boolean isInput){return isInput?input:output;}
        void validate(Context owner){if(input!=null)resolve(owner,input);if(output!=null)resolve(owner,output);}
        String label(boolean isInput){Pin pin=selected(isInput);return pin==null?"System chosen":pin.label();}
    }
    static Pin pin(AudioDeviceInfo actual,boolean input){
        if(actual==null||!(input?actual.isSource():actual.isSink()))throw new IllegalArgumentException("Audio direction mismatch");
        String description=String.valueOf(actual.getProductName()).strip();
        return new Pin(actual.getId(),actual.getType(),java.util.Objects.toString(actual.getAddress(),""),input,(description.isBlank()?"Connected device":description)+" · "+actual.getId());
    }
    private static boolean physical(AudioDeviceInfo actual,boolean input){
        // A microphone choice must never implicitly request call, remote
        // submix, echo-reference, virtual or media-system capture. Likewise
        // no virtual/remote broadcast output route is offered.
        if(input)return actual.isSource()&&switch(actual.getType()){
            case AudioDeviceInfo.TYPE_BUILTIN_MIC,AudioDeviceInfo.TYPE_WIRED_HEADSET,AudioDeviceInfo.TYPE_BLUETOOTH_SCO,
                 AudioDeviceInfo.TYPE_USB_DEVICE,AudioDeviceInfo.TYPE_USB_HEADSET,AudioDeviceInfo.TYPE_USB_ACCESSORY,
                 AudioDeviceInfo.TYPE_BLE_HEADSET,AudioDeviceInfo.TYPE_LINE_ANALOG -> true;
            default -> false;
        };
        return actual.isSink()&&switch(actual.getType()){
            case AudioDeviceInfo.TYPE_BUILTIN_EARPIECE,AudioDeviceInfo.TYPE_BUILTIN_SPEAKER,AudioDeviceInfo.TYPE_WIRED_HEADSET,
                 AudioDeviceInfo.TYPE_WIRED_HEADPHONES,AudioDeviceInfo.TYPE_BLUETOOTH_SCO,AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
                 AudioDeviceInfo.TYPE_USB_DEVICE,AudioDeviceInfo.TYPE_USB_HEADSET,AudioDeviceInfo.TYPE_USB_ACCESSORY,
                 AudioDeviceInfo.TYPE_BLE_HEADSET,AudioDeviceInfo.TYPE_BLE_SPEAKER,AudioDeviceInfo.TYPE_HEARING_AID,
                 AudioDeviceInfo.TYPE_HDMI,AudioDeviceInfo.TYPE_HDMI_ARC,AudioDeviceInfo.TYPE_HDMI_EARC,
                 AudioDeviceInfo.TYPE_LINE_ANALOG,AudioDeviceInfo.TYPE_LINE_DIGITAL,AudioDeviceInfo.TYPE_DOCK -> true;
            default -> false;
        };
    }
    static List<Pin> available(Context owner,boolean input){
        AudioManager manager=owner.getSystemService(AudioManager.class);if(manager==null)return List.of();
        ArrayList<Pin> routes=new ArrayList<>();
        for(AudioDeviceInfo actual:manager.getDevices(input?AudioManager.GET_DEVICES_INPUTS:AudioManager.GET_DEVICES_OUTPUTS))if(physical(actual,input))routes.add(pin(actual,input));
        return List.copyOf(routes);
    }
    static String[] labels(List<Pin> devices){String[] labels=new String[devices.size()+1];labels[0]="System chosen";for(int i=0;i<devices.size();i++)labels[i+1]=devices.get(i).label();return labels;}
    static AudioDeviceInfo resolve(Context owner,Pin exact){
        if(exact==null)return null;
        AudioManager manager=owner.getSystemService(AudioManager.class);
        if(manager!=null)for(AudioDeviceInfo actual:manager.getDevices(exact.input()?AudioManager.GET_DEVICES_INPUTS:AudioManager.GET_DEVICES_OUTPUTS))if(physical(actual,exact.input())&&exact.matches(actual))return actual;
        throw new IllegalStateException("Selected foreground audio device disconnected");
    }
}
