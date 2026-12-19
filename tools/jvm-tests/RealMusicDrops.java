import com.ledsync.phone.*;
import java.io.*; import java.nio.*; import java.nio.file.*;
// Feeds raw 48 kHz mono s16le clips through the analyser, prints drop and comeback times per clip.
public class RealMusicDrops {
  public static void main(String[] x) throws Exception {
    int SR=48000,HOP=960; java.lang.reflect.Field fd=AudioAnalyzer.class.getDeclaredField("drops"); fd.setAccessible(true);
    Class<?> dc=Class.forName("com.ledsync.phone.DropDetector");
    java.lang.reflect.Field fc=dc.getDeclaredField("count"), fl=dc.getDeclaredField("lifts"); fc.setAccessible(true); fl.setAccessible(true);
    java.util.List<String> idx=Files.readAllLines(Paths.get(x[0],"index.tsv"));
    int totD=0,totL=0,clips=0;
    for(String line:idx){ String[] p=line.split("\t"); byte[] raw=Files.readAllBytes(Paths.get(x[0],p[0]+".s16"));
      ShortBuffer sb=ByteBuffer.wrap(raw).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer(); short[] all=new short[sb.remaining()]; sb.get(all);
      AudioAnalyzer a=new AudioAnalyzer(SR); Object d=fd.get(a); short[] b=new short[HOP]; byte[] pk=new byte[44];
      int pd=0,pl=0; StringBuilder ev=new StringBuilder();
      java.lang.reflect.Field fb=dc.getDeclaredField("bassShort"), fr=dc.getDeclaredField("bassRef"), fbf=dc.getDeclaredField("bassFast"); fb.setAccessible(true); fr.setAccessible(true); fbf.setAccessible(true);
      java.lang.reflect.Field fbt=AudioAnalyzer.class.getDeclaredField("beats"); fbt.setAccessible(true); Object bt=fbt.get(a);
      java.lang.reflect.Field fconf=bt.getClass().getDeclaredField("confidence"); fconf.setAccessible(true);
      java.util.ArrayList<String> trace=new java.util.ArrayList<>();
      for(int f=0;(f+1)*HOP<=all.length;f++){ System.arraycopy(all,f*HOP,b,0,HOP); a.process(b,HOP,pk);
        int c=fc.getInt(d), l=fl.getInt(d);
        trace.add(String.format("%.0f/%.0f/%.2f", fbf.getDouble(d)-fr.getDouble(d), fb.getDouble(d)-fr.getDouble(d), fconf.getDouble(bt)));
        if(c!=pd||l!=pl){ ev.append(String.format(" %s%.1f",c!=pd?"D":"c",f/50.0));
          if(x.length>1){ StringBuilder t=new StringBuilder("\n    "); for(int k=Math.max(0,f-250);k<=f;k+=25) t.append(trace.get(k)).append(" "); ev.append(t); } }
        pd=c; pl=l; }
      clips++; totD+=pd; totL+=pl;
      if(ev.length()>0) System.out.println(p[0]+" "+p[2]+" bpm "+p[1]+":"+ev);
    }
    System.out.println("clips "+clips+", drops "+totD+", comebacks (incl. drops) "+totL);
  }
}
