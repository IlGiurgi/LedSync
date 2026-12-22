import com.ledsync.phone.*;
import java.awt.image.BufferedImage;
// "Words on the beat" on the 11x10 word clock: on a drop the whole face must light up (not only a few words),
// with the minute dots, then go back to the words and flash the real time. Argument: PNG timeline.
public class WordsDropTest {
  public static void main(String[] x) throws Exception {
    int SR=48000,HOP=960,W=11,H=10,N=114,S=12,DROP=250,F=520;
    java.lang.reflect.Field fd=AudioAnalyzer.class.getDeclaredField("drops"); fd.setAccessible(true);
    java.lang.reflect.Field fc=Class.forName("com.ledsync.phone.DropDetector").getDeclaredField("lifts"); fc.setAccessible(true);
    AudioAnalyzer a=new AudioAnalyzer(SR); DirectEffects fx=new DirectEffects(); java.util.Random r=new java.util.Random(3);
    short[] b=new short[HOP]; byte[] pk=new byte[44]; byte[] px=new byte[N*3]; long t=0;
    int[] snaps={240,DROP,DROP+3,DROP+12,DROP+40,DROP+70,DROP+100,DROP+140,DROP+170,DROP+200,DROP+215,DROP+240};
    BufferedImage img=new BufferedImage(snaps.length*(W*S+8), H*S+S+8, BufferedImage.TYPE_INT_RGB);
    int sn=0; double litBefore=0, litShow=0, dotsShow=0, litAfter=0; int nb=0, ns=0, na=0;
    for(int f=0;f<F;f++){
      for(int i=0;i<HOP;i++,t++){ double s=t/(double)SR, beat=s%0.5, eighth=s%0.25;
        double kick= beat<0.15? 0.7*Math.exp(-beat*25)*Math.sin(2*Math.PI*(50+80*Math.exp(-beat*40))*beat):0;
        double bass=0.25*Math.sin(2*Math.PI*55*s)*(0.6+0.4*Math.exp(-beat*6));
        double hat= eighth<0.03? 0.15*(r.nextDouble()-0.5)*Math.exp(-eighth*150):0;
        b[i]=(short)Math.max(-32768,Math.min(32767,(kick+bass+hat)*32767*0.8)); }
      a.process(b,HOP,pk);
      if(f==DROP){ Object d=fd.get(a); fc.setInt(d, fc.getInt(d)+1); }   // the detector found a drop
      fx.update(a); fx.renderMatrix(DirectEffects.WORDS,N,W,0,px); fx.applyDrop(px,N);   // as on the phone: the white drop flash on top
      int lit=0; for(int p=0;p<W*H;p++) if((px[p*3]&255)+(px[p*3+1]&255)+(px[p*3+2]&255)>90) lit++;
      int dots=0; for(int p=W*H;p<N;p++) if((px[p*3]&255)+(px[p*3+1]&255)+(px[p*3+2]&255)>90) dots++;
      if(f>150&&f<DROP){ litBefore+=lit; nb++; }
      else if(f>=DROP&&f<DROP+100){ litShow+=lit; dotsShow+=dots; ns++; }
      else if(f>DROP+240){ litAfter+=lit; na++; }
      if(sn<snaps.length&&f==snaps[sn]){ int ox=sn*(W*S+8);
        for(int p=0;p<N;p++){ int rgb=((px[p*3]&255)<<16)|((px[p*3+1]&255)<<8)|(px[p*3+2]&255);
          int gx=p<W*H? (p%W)*S : (p-W*H)*S*3, gy=p<W*H? (p/W)*S : H*S+2;
          int sz=p<W*H? S : S/2;
          for(int dy=1;dy<sz-1;dy++) for(int dx=1;dx<sz-1;dx++) img.setRGB(ox+gx+dx, gy+dy+2, rgb);} sn++; }
    }
    litBefore/=nb; litShow/=ns; dotsShow/=ns; litAfter/=na;
    System.out.printf("letters lit: before %.1f, drop %.1f (of %d), minute dots in drop %.1f, after %.1f%n",litBefore,litShow,W*H,dotsShow,litAfter);
    javax.imageio.ImageIO.write(img,"png",new java.io.File(x[0]));
    boolean ok=litShow>W*H*0.9 && dotsShow>3.5 && litBefore<W*H*0.5 && litAfter<W*H*0.5;
    System.out.println(ok?"ok":"FAIL"); if(!ok) System.exit(1);
  }
}
