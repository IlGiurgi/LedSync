import com.ledsync.phone.*;
import java.awt.image.BufferedImage;
// Word clock "only the time" (Tuning.clockTimeOnly) with an ordinary effect: only the letters of the current
// time and its minute dots may light. On a drop/comeback, by Tuning.clockDrop: nothing (even the white drop flash
// stays on the time), the whole clock lit up, or the effect on the whole clock for 5 s; then back to the time.
// Argument: PNG timeline.
public class ClockTimeOnlyTest {
  public static void main(String[] x) throws Exception {
    int SR=48000,HOP=960,W=11,H=10,N=114,S=12,DROP=250,F=520;
    Tuning.clockTimeOnly=true;
    java.lang.reflect.Field fd=AudioAnalyzer.class.getDeclaredField("drops"); fd.setAccessible(true);
    java.lang.reflect.Field fl=Class.forName("com.ledsync.phone.DropDetector").getDeclaredField("lifts"); fl.setAccessible(true);
    java.lang.reflect.Method tw=DirectEffects.class.getDeclaredMethod("italianTimeWords",int.class,int.class,int[].class); tw.setAccessible(true);
    java.lang.reflect.Field fw=DirectEffects.class.getDeclaredField("IT_WORDS"); fw.setAccessible(true); int[][] words=(int[][])fw.get(null);
    boolean ok=true;
    for(int mode=0;mode<3;mode++) for(int effect : new int[]{DirectEffects.ENERGY, DirectEffects.FIRE, DirectEffects.PULSE}){
      Tuning.clockDrop=mode;
      AudioAnalyzer a=new AudioAnalyzer(SR); DirectEffects fx=new DirectEffects(); java.util.Random r=new java.util.Random(3);
      short[] b=new short[HOP]; byte[] pk=new byte[44]; byte[] px=new byte[N*3]; long t=0;
      int[] snaps={200,240,DROP,DROP+12,DROP+60,DROP+150,DROP+200,DROP+260};
      BufferedImage img=new BufferedImage(snaps.length*(W*S+8), H*S+S+8, BufferedImage.TYPE_INT_RGB);
      int others=0;
      int sn=0, outside=0, wrongDots=0; double litShow=0; int ns=0, maxBefore=0;
      for(int f=0;f<F;f++){
        for(int i=0;i<HOP;i++,t++){ double s=t/(double)SR, beat=s%0.5, eighth=s%0.25;
          double kick= beat<0.15? 0.7*Math.exp(-beat*25)*Math.sin(2*Math.PI*(50+80*Math.exp(-beat*40))*beat):0;
          double bass=0.25*Math.sin(2*Math.PI*55*s)*(0.6+0.4*Math.exp(-beat*6));
          double hat= eighth<0.03? 0.15*(r.nextDouble()-0.5)*Math.exp(-eighth*150):0;
          b[i]=(short)Math.max(-32768,Math.min(32767,(kick+bass+hat)*32767*0.8)); }
        a.process(b,HOP,pk);
        if(f==DROP){ Object d=fd.get(a); fl.setInt(d, fl.getInt(d)+1); }
        fx.update(a); fx.renderMatrix(effect,N,W,0,px); fx.applyDrop(px,N);
        java.time.LocalTime now=java.time.LocalTime.now(); int[] dd=new int[1];
        boolean[] mask=new boolean[W*H]; for(int wd:(int[])tw.invoke(null,now.getHour(),now.getMinute(),dd)) for(int k=0;k<words[wd][2];k++) mask[words[wd][1]*W+words[wd][0]+k]=true;
        others=0; for(boolean m:mask) if(!m) others++;
        int lit=0, out=0; for(int p=0;p<W*H;p++){ int v=(px[p*3]&255)+(px[p*3+1]&255)+(px[p*3+2]&255); if(v>30){ lit++; if(!mask[p]) out++; } }
        int dots=0; for(int p=W*H;p<N;p++) if((px[p*3]&255)+(px[p*3+1]&255)+(px[p*3+2]&255)>0) dots++;
        int span=mode==1?200:mode==2?250:0;
        boolean inShow=f>=DROP&&f<DROP+span;
        if(!inShow){ outside+=out; if(dots>dd[0]) wrongDots++; if(f>100) maxBefore=Math.max(maxBefore,lit); }
        else if(f>=DROP+30&&f<DROP+220){ litShow+=out; ns++; }   // letters lit outside the time
        if(sn<snaps.length&&f==snaps[sn]){ int ox=sn*(W*S+8);
          for(int p=0;p<N;p++){ int rgb=((px[p*3]&255)<<16)|((px[p*3+1]&255)<<8)|(px[p*3+2]&255);
            int gx=p<W*H? (p%W)*S : (p-W*H)*S*3, gy=p<W*H? (p/W)*S : H*S+2; int sz=p<W*H? S : S/2;
            for(int dy=1;dy<sz-1;dy++) for(int dx=1;dx<sz-1;dx++) img.setRGB(ox+gx+dx, gy+dy+2, rgb);} sn++; }
      }
      litShow=ns==0?0:litShow/ns;
      // all lit: nearly every letter outside the time; effect everywhere: clearly some (the effect's own shape)
      boolean pass=outside==0 && wrongDots==0 && maxBefore>0 && (mode==0 || litShow>(mode==1?others*0.85:8));
      ok&=pass;
      System.out.printf("mode %d %-10s outside the time: %d, wrong minute dots: %d, time letters lit (max) %d, other letters lit in the drop %.1f  %s%n",
          mode, DirectEffects.NAMES[effect], outside, wrongDots, maxBefore, litShow, pass?"ok":"FAIL");
      if(effect==DirectEffects.ENERGY) javax.imageio.ImageIO.write(img,"png",new java.io.File(x[0].replace(".png","-"+mode+".png")));
    }
    if(!ok) System.exit(1);
  }
}
