// clang -target x86_64-pc-windows-msvc -O2 -ffreestanding -fno-stack-protector -mno-stack-arg-probe -fno-builtin -c idle.c -o idle.obj; a kernel32.def with the names below -> rust-lld -flavor link /lib /def:kernel32.def /machine:x64 /out:kernel32.lib; rust-lld -flavor link /subsystem:console /entry:start /nodefaultlib idle.obj kernel32.lib /out:idle.exe
typedef void *H; typedef unsigned long D; typedef struct { unsigned int lo, hi; } FT;
__declspec(dllimport) H __stdcall CreateThreadpoolTimer(void*,void*,void*);
__declspec(dllimport) void __stdcall CloseThreadpoolTimer(H);
__declspec(dllimport) H __stdcall GetCurrentProcess(void);
__declspec(dllimport) int __stdcall GetProcessTimes(H,FT*,FT*,FT*,FT*);
__declspec(dllimport) void __stdcall Sleep(unsigned int);
__declspec(dllimport) H __stdcall GetStdHandle(unsigned int);
__declspec(dllimport) int __stdcall WriteFile(H,const void*,unsigned int,unsigned int*,void*);
__declspec(dllimport) void __stdcall ExitProcess(unsigned int);
static void __stdcall cb(void*a,void*b,void*c){}
static unsigned long long used(void){ FT c,e,k,u; GetProcessTimes(GetCurrentProcess(),&c,&e,&k,&u); return (((unsigned long long)k.hi<<32)|k.lo)+(((unsigned long long)u.hi<<32)|u.lo); }
static void say(const char*w, unsigned long long n){ char b[64]; int i=0; while(*w) b[i++]=*w++; char d[24]; int k=0; do{ d[k++]='0'+n%10; n/=10; }while(n); while(k) b[i++]=d[--k]; b[i++]=' '; b[i++]='m'; b[i++]='s'; b[i++]='\r'; b[i++]='\n'; unsigned int did; WriteFile(GetStdHandle((unsigned)-11),b,i,&did,0); }
void start(void){
  unsigned long long a=used(); Sleep(4000); say("without a timer: ", (used()-a)/10000);
  H t=CreateThreadpoolTimer(cb,0,0); a=used(); Sleep(5000); say("with an idle timer: ", (used()-a)/10000);
  CloseThreadpoolTimer(t); ExitProcess(0);
}
