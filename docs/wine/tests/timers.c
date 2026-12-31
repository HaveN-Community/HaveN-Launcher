// clang -target x86_64-pc-windows-msvc -O2 -ffreestanding -fno-stack-protector -mno-stack-arg-probe -fno-builtin -c timers.c -o timers.obj; a kernel32.def with the names below -> rust-lld -flavor link /lib /def:kernel32.def /machine:x64 /out:kernel32.lib; rust-lld -flavor link /subsystem:console /entry:start /nodefaultlib timers.obj kernel32.lib /out:timers.exe
typedef void *H; typedef unsigned int U; typedef long long Q; typedef struct { U lo, hi; } FT;
#define I __declspec(dllimport)
I H __stdcall CreateThreadpoolTimer(void*,void*,void*); I void __stdcall SetThreadpoolTimer(H,FT*,U,U); I void __stdcall WaitForThreadpoolTimerCallbacks(H,int); I void __stdcall CloseThreadpoolTimer(H);
I H __stdcall GetCurrentProcess(void); I int __stdcall GetProcessTimes(H,FT*,FT*,FT*,FT*); I void __stdcall Sleep(U); I H __stdcall GetStdHandle(U); I int __stdcall WriteFile(H,const void*,U,U*,void*); I void __stdcall ExitProcess(U);
I int __stdcall QueryPerformanceCounter(Q*); I int __stdcall QueryPerformanceFrequency(Q*); I void __stdcall GetSystemTimeAsFileTime(FT*);
I H __stdcall CreateWaitableTimerW(void*,int,void*); I int __stdcall SetWaitableTimer(H,Q*,int,void*,void*,int); I int __stdcall CancelWaitableTimer(H); I U __stdcall WaitForSingleObject(H,U); I H __stdcall CreateEventW(void*,int,int,void*); I int __stdcall SetEvent(H);
static volatile int n; static H ev;
static void __stdcall cb(void*a,void*b,void*c){ n++; SetEvent(ev); }
static Q f; static int now(void){ Q q; QueryPerformanceCounter(&q); return (int)(q*1000/f); }
static void say(const char*w,int v){ char b[90]; int i=0; while(*w) b[i++]=*w++; if(v<0){ b[i++]='-'; v=-v; } char d[16]; int k=0; do{ d[k++]='0'+v%10; v/=10; }while(v); while(k) b[i++]=d[--k]; b[i++]='\r'; b[i++]='\n'; U did; WriteFile(GetStdHandle((U)-11),b,i,&did,0); }
static FT rel(int ms){ Q q=-(Q)ms*10000; FT r; r.lo=(U)q; r.hi=(U)(q>>32); return r; }
static FT abso(int ms){ FT t; GetSystemTimeAsFileTime(&t); Q q=(((Q)t.hi<<32)|t.lo)+(Q)ms*10000; t.lo=(U)q; t.hi=(U)(q>>32); return t; }
static int used(void){ FT c,e,k,u; GetProcessTimes(GetCurrentProcess(),&c,&e,&k,&u); return (int)((((Q)k.hi<<32|k.lo)+((Q)u.hi<<32|u.lo))/10000); }
void start(void){
  QueryPerformanceFrequency(&f); ev=CreateEventW(0,0,0,0); int a; FT t; Q q; H w=CreateWaitableTimerW(0,0,0);
  H p=CreateThreadpoolTimer(cb,0,0);
  a=now(); t=rel(300); SetThreadpoolTimer(p,&t,0,0); say("300 ms, one time, came: ", WaitForSingleObject(ev,2000)); say("  after ms: ", now()-a);
  a=now(); t=abso(300); SetThreadpoolTimer(p,&t,0,0); say("300 ms by the clock came: ", WaitForSingleObject(ev,2000)); say("  after ms: ", now()-a);
  n=0; t=rel(50); SetThreadpoolTimer(p,&t,50,0); Sleep(1020); SetThreadpoolTimer(p,0,0,0); WaitForThreadpoolTimerCallbacks(p,1); say("every 50 ms for 1 s, times: ", n);
  a=now(); q=-2500000; SetWaitableTimer(w,&q,0,0,0,0); say("waitable 250 ms came: ", WaitForSingleObject(w,2000)); say("  after ms: ", now()-a);
  a=now(); t=abso(250); q=((Q)t.hi<<32)|t.lo; SetWaitableTimer(w,&q,0,0,0,0); say("waitable by the clock came: ", WaitForSingleObject(w,2000)); say("  after ms: ", now()-a);
  q=-2000000; SetWaitableTimer(w,&q,100,0,0,0); a=now(); for(int k=0;k<5;k++) WaitForSingleObject(w,2000); say("200 and 4 x 100 ms, after ms: ", now()-a); CancelWaitableTimer(w);
  q=0; SetWaitableTimer(w,&q,0,0,0,0); say("at once came: ", WaitForSingleObject(w,100));
  q=(Q)0x8000000000000001ULL; SetWaitableTimer(w,&q,0,0,0,0); say("in 29000 years (258 is right): ", WaitForSingleObject(w,200));
  q=(Q)0xC000000000000001ULL; SetWaitableTimer(w,&q,0,0,0,0); say("in 14600 years (258 is right): ", WaitForSingleObject(w,200));
  a=now(); WaitForSingleObject(ev,150); say("wait of 150 ms, after ms: ", now()-a);
  a=used(); Sleep(2000); say("work while nothing happens, ms: ", used()-a);
  ExitProcess(0);
}
