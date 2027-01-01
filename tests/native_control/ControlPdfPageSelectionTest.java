package com.asterion.control;

import java.util.Set;

public final class ControlPdfPageSelectionTest {
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    public static void main(String[] args){
        check(ControlPdfPageSelection.explicit("Compare pages 4–8, p. 12 and pp. 17-15",20).equals(Set.of(4,5,6,7,8,12,15,16,17)),"Explicit ranges and multiple independent references");
        check(ControlPdfPageSelection.explicit("Compare les pages 2 à 5 et la page 11",10).equals(Set.of(2,3,4,5)),"French range addresses, no fabricated page 11");
        check(ControlPdfPageSelection.explicit("page 0 and page 100",10).isEmpty(),"Out of bound lone address");
        var full=ControlPdfPageSelection.extent(612,792,8_000_000);
        check(full!=null&&full.height()==960,"Full resolution where budget permits");
        var smaller=ControlPdfPageSelection.extent(612,792,470_000);
        check(smaller!=null&&smaller.rasterBytes()<=470_000&&smaller.height()<full.height(),"Adapt to range page budget");
        check(Math.abs((double)smaller.width()/smaller.height()-612.0/792)<0.003,"Preserve geometry");
        check(ControlPdfPageSelection.extent(612,792,1000)==null,"Do not invent unusable image");
        System.out.println("Control PDF page addresses and raster admission passed");
    }
}
