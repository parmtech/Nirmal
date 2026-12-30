/* C equivalent of gdt_bench.nirmal: same install+validate+
   decode operations, same checksum, noinline to match the
   cross-module call boundary. */
#include <stdint.h>
static uint64_t slot[16];
__attribute__((noinline)) static int install(int s,int kind,int dpl){
    if(s<1||s>=16) return 0;
    if(dpl!=0&&dpl!=3) return 0;
    if(kind!=1&&kind!=2) return 0;
    uint64_t access=kind==1?154:146, flags=kind==1?10:12;
    access+=(uint64_t)dpl*32;
    slot[s]=65535|(access<<40)|(15ULL<<48)|(flags<<52);
    return 1;
}
__attribute__((noinline)) static int validate(int s){
    uint64_t w=slot[s];
    if(w==0) return 0;
    uint64_t access=(w>>40)&255, flags=(w>>52)&15;
    if((w&1099511627775ULL)!=65535) return 0;
    if(((w>>48)&15)!=15) return 0;
    uint64_t typ=access&15;
    int k=(typ==10&&flags==10)?1:(typ==2&&flags==12)?2:-1;
    if(k<0) return 0;
    uint64_t d=(w>>45)&3;
    return d==0||d==3;
}
int main(void){
    uint64_t sum=0;
    for(long i=0;i<20000000;i++){
        if(!install(1,1,0)) return 1;
        if(!validate(1)) return 2;
        sum+=(slot[1]>>40)&255;
    }
    return (int)(sum%251);
}
