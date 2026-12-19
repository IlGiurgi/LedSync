import com.ledsync.phone.*;
import java.nio.*; import java.nio.file.*;
// Real rhythmic clips with the bass cut out (high-pass 250 Hz) for N bars from 9 s, then back at once:
// a breakdown + drop made from real music. Reports how often a drop / comeback is found right at the return.
public class CutBass {
  public static void main(String[] x) throws Exception {
    int SR=48000,HOP=960; java.lang.reflect.Field fd=AudioAnalyzer.class.getDeclaredField("drops"); fd.setAccessible(true);
    Class<?> dc=Class.forName("com.ledsync.phone.DropDetector");
    java.lang.reflect.Field fc=dc.getDeclaredField("count"), fl=dc.getDeclaredField("lifts"); fc.setAccessible(true); fl.setAccessible(true);
    String rx="(?i).*(techno|house|trance|drum n bass|garage|dubstep|disco|electro(?!nic)|bassline|breakbeat|edm|dance|reggaeton|hip hop|trap).*";
    double[] barsList=x.length>2?new double[]{Double.parseDouble(x[2])}:new double[]{1,2,4,8};
    for(double bars:barsList){ int n=0, drops=0, lifts=0, early=0, onTime=0;
      for(String line:Files.readAllLines(Paths.get(x[0],"index.tsv"))){ String[] p=line.split("\t"); if(!p[2].matches(rx)) continue;
        double bpm=Double.parseDouble(p[1]); double from=9, to=from+bars*4*60/bpm; if(to>28) continue;
        byte[] raw=Files.readAllBytes(Paths.get(x[0],p[0]+".s16"));
        ShortBuffer sb=ByteBuffer.wrap(raw).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer(); short[] all=new short[sb.remaining()]; sb.get(all);
        // biquad high-pass 250 Hz
        double w0=2*Math.PI*250/SR, al=Math.sin(w0)/(2*0.7071), c=Math.cos(w0), a0=1+al;
        double b0=(1+c)/2/a0, b1=-(1+c)/a0, b2=(1+c)/2/a0, a1=-2*c/a0, a2=(1-al)/a0; double x1=0,x2=0,y1=0,y2=0;
        for(int i=0;i<all.length;i++){ double s=i/(double)SR, in=all[i]; double y=b0*in+b1*x1+b2*x2-a1*y1-a2*y2; x2=x1;x1=in;y2=y1;y1=y;
          double m= s<from||s>to ? 0 : Math.min(1, Math.min((s-from)/0.02, (to-s)/0.02));
          all[i]=(short)Math.max(-32768,Math.min(32767, in*(1-m)+y*m)); }
        AudioAnalyzer a=new AudioAnalyzer(SR); Object d=fd.get(a); short[] b=new short[HOP]; byte[] pk=new byte[44];
        int firstD=-1, firstL=-1; double conf9=0, minShort=0, maxJump=-99;
        java.lang.reflect.Field fcf=dc.getDeclaredField("beatConf"), fbs=dc.getDeclaredField("bassShort"), fbr=dc.getDeclaredField("bassRef"), fbf=dc.getDeclaredField("bassFast"), fbm=dc.getDeclaredField("bassMid");
        for(var q:new java.lang.reflect.Field[]{fcf,fbs,fbr,fbf,fbm}) q.setAccessible(true);
        for(int f=0;(f+1)*HOP<=all.length;f++){ System.arraycopy(all,f*HOP,b,0,HOP); a.process(b,HOP,pk);
          if(f==(int)(from*50)) conf9=fcf.getDouble(d);
          if(f>from*50&&f<to*50) minShort=Math.min(minShort,fbs.getDouble(d)-fbr.getDouble(d));
          if(f>=to*50-2&&f<to*50+15) maxJump=Math.max(maxJump,fbf.getDouble(d)-fbm.getDouble(d));
          if(fc.getInt(d)>0&&firstD<0) firstD=f; if(fl.getInt(d)>0&&firstL<0) firstL=f; }
        n++; if(firstD>=0) drops++; if(firstL>=0) lifts++;
        int ret=(int)(to*50); int ev=firstL>=0?firstL:firstD;
        if(ev>=0 && ev<ret-5) early++; if(ev>=ret-5 && ev<=ret+15) onTime++;
        if(x.length>1) System.out.printf("  %s %-40.40s conf %.2f gap %.0f jump %.0f D %s c %s (return %.2f)%n",p[0],p[2],conf9,minShort,maxJump,firstD<0?"-":String.format("%.2f",firstD/50.0),firstL<0?"-":String.format("%.2f",firstL/50.0),to);
      }
      System.out.printf("bass cut for %.0f bars: %d clips, drop found in %d, comeback in %d, on time %d, before the return %d%n",bars,n,drops,lifts,onTime,early);
    }
  }
}
