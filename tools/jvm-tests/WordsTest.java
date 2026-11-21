import com.ledsync.phone.*;
import java.lang.reflect.*;
// "Words on the beat": the time words must match what the Italian word clock shows.
public class WordsTest {
  static final String[] W={"SONO","LE","ORE","È","L'UNA","DUE","TRE","OTTO","NOVE","DIECI","UNDICI","DODICI","SETTE","QUATTRO","SEI","CINQUE","MENO","E","UN","QUARTO","VENTI","CINQUE","DIECI","MEZZA"};
  public static void main(String[] a) throws Exception {
    Method m=DirectEffects.class.getDeclaredMethod("italianTimeWords",int.class,int.class,int[].class); m.setAccessible(true);
    String[][] cases={{"13","0","È L'UNA"},{"1","7","È L'UNA E CINQUE ..2"},{"10","45","SONO LE UNDICI MENO UN QUARTO"},{"0","30","SONO LE DODICI E MEZZA"},
      {"12","0","SONO LE DODICI ORE"},{"23","38","SONO LE DODICI MENO VENTI CINQUE ..3"},{"16","20","SONO LE QUATTRO E VENTI"},{"12","50","È L'UNA MENO DIECI"}};
    boolean ok=true;
    for(String[] c:cases){ int[] d=new int[1]; int[] ws=(int[])m.invoke(null,Integer.parseInt(c[0]),Integer.parseInt(c[1]),d);
      StringBuilder sb=new StringBuilder(); for(int w:ws) sb.append(sb.length()>0?" ":"").append(W[w]); if(d[0]>0) sb.append(" ..").append(d[0]);
      boolean p=sb.toString().equals(c[2]); ok&=p; System.out.printf("%2s:%02d  %-40s %s%n",c[0],Integer.parseInt(c[1]),sb,p?"ok":"FAIL (want "+c[2]+")"); }
    if(!ok) System.exit(1);
  }
}
