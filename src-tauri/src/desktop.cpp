#include <dwmapi.h>
#define NOMINMAX
#include <windows.h>
#include <shlobj.h>
#include <mmdeviceapi.h>
#include <endpointvolume.h>
#include <pdh.h>
#include <pdhmsg.h>
#include <dxgi.h>
#include <psapi.h>
#include <tlhelp32.h>
#include <commctrl.h>
#include <map>
#include <vector>
#include <string>
#include <mutex>
#include <algorithm>
using namespace std;

extern "C" int audio_control(int action,int value){
 auto hr=CoInitializeEx(nullptr,COINIT_MULTITHREADED);
 IMMDeviceEnumerator* en=nullptr; IMMDevice* dev=nullptr; IAudioEndpointVolume* ep=nullptr;
 int result=-1;
 if(SUCCEEDED(CoCreateInstance(__uuidof(MMDeviceEnumerator),nullptr,CLSCTX_ALL,IID_PPV_ARGS(&en)))&&
 SUCCEEDED(en->GetDefaultAudioEndpoint(eRender,eMultimedia,&dev))&&
 SUCCEEDED(dev->Activate(__uuidof(IAudioEndpointVolume),CLSCTX_ALL,nullptr,(void**)&ep))){
    float v=0;
    HRESULT ok=action==1?ep->SetMasterVolumeLevelScalar(value/100.f,nullptr):action==2?ep->SetMute(value!=0,nullptr):S_OK;
    if(SUCCEEDED(ok)&&SUCCEEDED(ep->GetMasterVolumeLevelScalar(&v)))result=int(v*100+0.5);
 }
 if(ep)ep->Release();if(dev)dev->Release();if(en)en->Release();
 if(SUCCEEDED(hr))CoUninitialize();
 return result;
}
extern "C" bool trash_file(const wchar_t* path){
 wstring list(path);list.push_back(0);
 SHFILEOPSTRUCTW op{};op.wFunc=FO_DELETE;op.pFrom=list.c_str();op.fFlags=FOF_ALLOWUNDO|FOF_WANTNUKEWARNING;
 return SHFileOperationW(&op)==0&&!op.fAnyOperationsAborted;
}
extern "C" bool empty_trash(){return SUCCEEDED(SHEmptyRecycleBinW(nullptr,nullptr,0));}
static int binding=0;
static UINT activeMods=0,activeKey=0;
static LRESULT CALLBACK commandProc(HWND h,UINT m,WPARAM w,LPARAM l,UINT_PTR id,DWORD_PTR callback){
 if(m==WM_HOTKEY && binding && w==binding){
    reinterpret_cast<void(*)()>(callback)();
    return 0;
 }
 if(m==WM_NCDESTROY){
    if(binding)UnregisterHotKey(h,binding);
    RemoveWindowSubclass(h,commandProc,id);
 }
 return DefSubclassProc(h,m,w,l);
}
// Only called on the window thread. Keep the current binding until the new one succeeds.
extern "C" bool hotkeys(HWND h,UINT mods,UINT vk,void(*show)()){
 if(!SetWindowSubclass(h,commandProc,578,reinterpret_cast<DWORD_PTR>(show)))return false;
 if(binding && activeMods==mods && activeKey==vk)return true;
 int next=binding==42?43:42;
 if(!RegisterHotKey(h,next,mods|MOD_NOREPEAT,vk))return false;
 if(binding)UnregisterHotKey(h,binding);
 binding=next;activeMods=mods;activeKey=vk;
 return true;
}
extern "C" void trim_idle(){EmptyWorkingSet(GetCurrentProcess());}
static void positionBar(HWND h){
 APPBARDATA data{sizeof(data)};data.hWnd=h;data.uEdge=ABE_RIGHT;
 MONITORINFO info{sizeof(info)};GetMonitorInfoW(MonitorFromWindow(h,MONITOR_DEFAULTTOPRIMARY),&info);
 data.rc=info.rcMonitor;
 SHAppBarMessage(ABM_QUERYPOS,&data);
 data.rc.left=data.rc.right-MulDiv(300,GetDpiForWindow(h),96);
 SHAppBarMessage(ABM_SETPOS,&data);
 auto r=data.rc;SetWindowPos(h,HWND_TOPMOST,r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOACTIVATE);
}
static LRESULT CALLBACK barProc(HWND h,UINT m,WPARAM w,LPARAM l,UINT_PTR id,DWORD_PTR){
 static bool busy=false;
 if(m==WM_APP+427 && w==ABN_POSCHANGED&&!busy){busy=true;positionBar(h);busy=false;}
 if(m==WM_DESTROY){
 APPBARDATA data{sizeof(data)};data.hWnd=h;RemoveWindowSubclass(h,barProc,id);SHAppBarMessage(ABM_REMOVE,&data);}
 return DefSubclassProc(h,m,w,l);
}
extern "C" bool dock_bar(HWND h){
 APPBARDATA data{sizeof(data)};data.hWnd=h;data.uCallbackMessage=WM_APP+427;
 if(!SHAppBarMessage(ABM_NEW,&data))return false;
 if(!SetWindowSubclass(h,barProc,577,0)){SHAppBarMessage(ABM_REMOVE,&data);return false;}
 positionBar(h);return true;
}
struct Reading{ULONGLONG time,io,born;};
static ULONGLONG ticks(FILETIME v){return ((ULONGLONG)v.dwHighDateTime<<32)+v.dwLowDateTime;}
static BOOL CALLBACK windowList(HWND h,LPARAM data){
 if(IsWindowVisible(h)&&GetWindowTextLengthW(h)&&!GetWindow(h,GW_OWNER)){
 DWORD id;GetWindowThreadProcessId(h,&id);((map<DWORD,bool>*)data)->emplace(id,true);}
 return TRUE;
}
#include <psapi.h>
#include <cwctype>
struct Record {
 DWORD parent=0,count=1;
 ULONGLONG born=0;
 wstring name;
 double ram=0,cpu=0,gpu=0,disk=0;
};
using Row=void(*)(void*,DWORD,const wchar_t*,double,double,double,double,ULONGLONG,DWORD,bool);
static HWND appWindow(DWORD pid){
 for(HWND w=GetTopWindow(nullptr);w;w=GetWindow(w,GW_HWNDNEXT)){
 DWORD id=0;GetWindowThreadProcessId(w,&id);
 if(id==pid&&IsWindowVisible(w)&&GetWindowTextLengthW(w)>0&&!GetWindow(w,GW_OWNER)&&!(GetWindowLongPtrW(w,GWL_EXSTYLE)&WS_EX_TOOLWINDOW))return w;
 }
 return nullptr;
}
static bool ordinary(HANDLE proc,DWORD pid){
 if(pid==GetCurrentProcessId()||pid<=4)return false;
 BOOL critical=TRUE;
 if(!IsProcessCritical(proc,&critical)||critical)return false;
 DWORD session=0,ours=0;
 if(!ProcessIdToSessionId(pid,&session)||!ProcessIdToSessionId(GetCurrentProcessId(),&ours)||!session||ours!=session)return false;
 wchar_t path[32768],root[MAX_PATH];DWORD n=32768;
 if(!QueryFullProcessImageNameW(proc,0,path,&n)||!GetWindowsDirectoryW(root,MAX_PATH)||!_wcsnicmp(path,root,wcslen(root)))return false;
 HANDLE token=nullptr,self=nullptr;bool safe=false;
 if(OpenProcessToken(proc,TOKEN_QUERY,&token)&&OpenProcessToken(GetCurrentProcess(),TOKEN_QUERY,&self)){
 BYTE u[512],me[512];DWORD size;TOKEN_ELEVATION high{};
 safe=GetTokenInformation(token,TokenElevation,&high,sizeof high,&size)&&!high.TokenIsElevated&&
 GetTokenInformation(token,TokenUser,u,sizeof u,&size)&&GetTokenInformation(self,TokenUser,me,sizeof me,&size)&&
 EqualSid(((TOKEN_USER*)u)->User.Sid,((TOKEN_USER*)me)->User.Sid);
 }
 if(token)CloseHandle(token);if(self)CloseHandle(self);
 return safe;
}
extern "C" bool inspect_app(DWORD pid,ULONGLONG born,wchar_t* path,bool close){
 HANDLE h=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);if(!h)return false;
 FILETIME c,e,k,u;DWORD n=32768;
 bool ok=GetProcessTimes(h,&c,&e,&k,&u)&&ticks(c)==born;
 if(ok&&close){
 HWND win=appWindow(pid);DWORD actual=0;
 ok=win&&ordinary(h,pid)&&GetWindowThreadProcessId(win,&actual)&&pid==actual&&PostMessageW(win,WM_CLOSE,0,0);
 }else if(ok)ok=QueryFullProcessImageNameW(h,0,path,&n);
 CloseHandle(h);return ok;
}
using Engines=map<DWORD,map<wstring,double>>;
static void collect(PDH_HCOUNTER counter,map<DWORD,double>& values,Engines* engines){
 DWORD bytes=0,count=0;
 if(!counter||PdhGetFormattedCounterArrayW(counter,PDH_FMT_DOUBLE,&bytes,&count,nullptr)!=PDH_MORE_DATA)return;
 vector<BYTE> mem(bytes);auto rows=(PDH_FMT_COUNTERVALUE_ITEM_W*)mem.data();
 if(PdhGetFormattedCounterArrayW(counter,PDH_FMT_DOUBLE,&bytes,&count,rows)!=ERROR_SUCCESS)return;
 map<wstring,double> totals;
 for(DWORD i=0;i<count;i++){
 auto p=rows[i].szName;auto v=rows[i].FmtValue;
 if(!p||v.CStatus>1)continue;
 if(engines){
 DWORD pid=0; if(swscanf_s(p,L"pid_%lu",&pid)!=1)continue;
 values[pid]=max(values[pid],v.doubleValue);
 auto key=wcsstr(p,L"luid_");if(key){totals[key]+=v.doubleValue;(*engines)[pid][key]+=v.doubleValue;}
 }else values[0]+=v.doubleValue;
 }
 for(auto&kv:totals)values[0]=max(values[0],kv.second);
}
extern "C" void metrics(double* total,Row row,void* context){
 static mutex lock;lock_guard<mutex> guard(lock);
 static PDH_HQUERY query=nullptr;static PDH_HCOUNTER gpu=nullptr,mem=nullptr;
 static map<DWORD,Reading> previous;
 static ULONGLONG last=0,idle=0,ms=0;
 if(!query&&PdhOpenQueryW(nullptr,0,&query)==ERROR_SUCCESS){
 PdhAddEnglishCounterW(query,L"\\GPU Engine(*)\\Utilization Percentage",0,&gpu);
 PdhAddEnglishCounterW(query,L"\\GPU Adapter Memory(*)\\Dedicated Usage",0,&mem);
 }
 map<DWORD,double> graphics,memory;
 Engines engines,groupEngines;
 if(query){PdhCollectQueryData(query);collect(gpu,graphics,&engines);collect(mem,memory,nullptr);}
 MEMORYSTATUSEX ram{sizeof(ram)};GlobalMemoryStatusEx(&ram);
 const double mb=1048576.;
 total[0]=(ram.ullTotalPhys-ram.ullAvailPhys)/mb;total[1]=ram.ullTotalPhys/mb;
 total[2]=memory.count(0)?memory[0]/mb:-1;total[3]=0;total[4]=graphics.count(0)?min(100.,graphics[0]):-1;
 IDXGIFactory* factory=nullptr;
 if(SUCCEEDED(CreateDXGIFactory(__uuidof(IDXGIFactory),(void**)&factory))){
 IDXGIAdapter* card=nullptr;
 for(UINT i=0;factory->EnumAdapters(i,&card)==S_OK;i++){
 DXGI_ADAPTER_DESC desc{};card->GetDesc(&desc);
 if(desc.VendorId!=0x1414)total[3]+=desc.DedicatedVideoMemory/mb;
 card->Release();}
 factory->Release();}
 FILETIME t,k,u;GetSystemTimes(&t,&k,&u);
 auto now=ticks(k)+ticks(u),dt=now-last,elapsed=GetTickCount64()-ms;
 total[5]=last&&dt?clamp(100.-100.*(ticks(t)-idle)/dt,0.,100.):0;
 map<DWORD,bool> visible;EnumWindows(windowList,(LPARAM)&visible);
 map<DWORD,Reading> current;
 map<DWORD,Record> records;
 HANDLE snap=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0);
 PROCESSENTRY32W pe{sizeof(pe)};
 if(snap!=INVALID_HANDLE_VALUE){
 if(Process32FirstW(snap,&pe))do{
 DWORD pid=pe.th32ProcessID;if(!pid)continue;
 HANDLE proc=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);if(!proc)continue;
 struct Extended{PROCESS_MEMORY_COUNTERS_EX base;SIZE_T privateWS;ULONGLONG sharedCommit;};
 Extended pm{};pm.base.cb=sizeof(pm);IO_COUNTERS io{};FILETIME c,e,a,b;
 bool ok=GetProcessTimes(proc,&c,&e,&a,&b)&&GetProcessMemoryInfo(proc,(PROCESS_MEMORY_COUNTERS*)&pm,sizeof(pm));
 GetProcessIoCounters(proc,&io);CloseHandle(proc);if(!ok)continue;
 Reading r{ticks(a)+ticks(b),io.ReadTransferCount+io.WriteTransferCount,ticks(c)};current[pid]=r;
 double cpu=0,disk=0;
 if(previous.count(pid)&&previous[pid].born==r.born&&dt&&elapsed){
 auto old=previous[pid];if(r.time>=old.time)cpu=100.*(r.time-old.time)/dt;
 if(r.io>=old.io)disk=1000.*(r.io-old.io)/elapsed/mb;}
 double usage=(pm.privateWS?pm.privateWS:pm.base.WorkingSetSize)/mb;
 records[pid]={pe.th32ParentProcessID,1,ticks(c),pe.szExeFile,usage,cpu,graphics[pid],disk};
 }while(Process32NextW(snap,&pe));
 CloseHandle(snap);}
 map<DWORD,Record> groups;
 for(auto& [pid,r]:records){
 DWORD root=pid;
 for(int depth=0;depth<16;depth++){
 auto& child=records.at(root);
 auto p=records.find(child.parent);
 if(p==records.end()||p->second.born>=child.born||root==GetCurrentProcessId())break;
 if(_wcsicmp(child.name.c_str(),p->second.name.c_str())&&
 (visible.count(root)||(_wcsicmp(child.name.c_str(),L"msedgewebview2.exe")&&p->first!=GetCurrentProcessId())))break;
 if(p->first==GetCurrentProcessId()&&_wcsicmp(child.name.c_str(),L"msedgewebview2.exe"))break;
 root=p->first;
 }
 auto [it,added]=groups.try_emplace(root,records.at(root));
 if(pid!=root){auto& g=it->second;g.ram+=r.ram;g.cpu+=r.cpu;g.disk+=r.disk;g.count++;}
 if(engines.count(pid))for(auto& [key,v]:engines.at(pid)){
    auto& value=groupEngines[root][key];value+=v;
    it->second.gpu=max(it->second.gpu,value);
 }
 }
 for(auto& [pid,r]:groups){
 if(!visible.count(pid)&&pid!=GetCurrentProcessId()&&r.ram<=220&&r.cpu<=2&&r.gpu<=2&&r.disk<=4)continue;
 bool allow=false;
 if(visible.count(pid)){
 auto h=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);
 if(h){allow=ordinary(h,pid);CloseHandle(h);}
 }
 row(context,pid,r.name.c_str(),r.ram,min(100.,r.cpu),graphics.count(0)?min(100.,r.gpu):-1,r.disk,r.born,r.count,allow);
 }
 previous.swap(current);idle=ticks(t);last=now;ms=GetTickCount64();
}
struct Displaced {HWND window;RECT before,after;DWORD pid;};
static map<HWND,vector<Displaced>> moves;
static mutex layoutLock;
extern "C" void make_space(HWND widget,bool removing){
 lock_guard<mutex> guard(layoutLock);
 for(auto& d:moves[widget]){
 RECT r;DWORD pid=0;
 if(GetWindowThreadProcessId(d.window,&pid)&&pid==d.pid&&GetWindowRect(d.window,&r)&&EqualRect(&r,&d.after)&&!IsZoomed(d.window)&&!IsIconic(d.window))
 SetWindowPos(d.window,nullptr,d.before.left,d.before.top,0,0,SWP_NOACTIVATE|SWP_NOSIZE|SWP_NOZORDER|SWP_ASYNCWINDOWPOS);
 }
 moves.erase(widget);
 if(removing)return;
 RECT card;if(!GetWindowRect(widget,&card))return;
 InflateRect(&card,10,10);
 auto monitor=MonitorFromWindow(widget,MONITOR_DEFAULTTONEAREST);
 MONITORINFO info{sizeof info};if(!GetMonitorInfoW(monitor,&info))return;
 auto work=info.rcWork;
 for(HWND h=GetTopWindow(nullptr);h;h=GetWindow(h,GW_HWNDNEXT)){
 RECT r,overlap;DWORD pid=0;
 if(!IsWindowVisible(h)||IsIconic(h)||IsZoomed(h)||GetWindow(h,GW_OWNER)||!(GetWindowLongPtrW(h,GWL_STYLE)&WS_THICKFRAME)||!GetWindowTextLengthW(h)||!GetWindowRect(h,&r)||!IntersectRect(&overlap,&card,&r)||MonitorFromWindow(h,MONITOR_DEFAULTTONULL)!=monitor)continue;
 DWORD cloaked=0;if(FAILED(DwmGetWindowAttribute(h,DWMWA_CLOAKED,&cloaked,sizeof cloaked))||cloaked)continue;
 GetWindowThreadProcessId(h,&pid);auto proc=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);
 if(!proc)continue;bool allowed=ordinary(proc,pid);CloseHandle(proc);if(!allowed)continue;
 RECT best=r;LONG cost=LONG_MAX;
 POINT shifts[]={{card.left-r.right,0},{card.right-r.left,0},{0,card.top-r.bottom},{0,card.bottom-r.top}};
 for(auto shift:shifts){
 RECT a=r;OffsetRect(&a,shift.x,shift.y);
 LONG delta=abs(shift.x)+abs(shift.y);
 if(a.left>=work.left-8&&a.top>=work.top&&a.right<=work.right+8&&a.bottom<=work.bottom+8&&delta<cost){best=a;cost=delta;}
 }
 if(cost!=LONG_MAX&&SetWindowPos(h,nullptr,best.left,best.top,0,0,SWP_NOACTIVATE|SWP_NOSIZE|SWP_NOZORDER|SWP_ASYNCWINDOWPOS))
 moves[widget].push_back({h,r,best,pid});
 }
}

