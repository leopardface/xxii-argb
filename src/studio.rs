// Native host. Only local bundled content can submit colours or preferences.
use super::{drivers::*, usb};
use serde_json::{json, Value as V};
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalSize, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::ControlFlow,
    platform::windows::{IconExtWindows, WindowBuilderExtWindows},
    window::{Icon as WindowIcon, Theme, WindowBuilder},
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
};
use windows::{
    core::PWSTR,
    Win32::{
        Foundation::CloseHandle,
        Graphics::Gdi::*,
        System::Threading::*,
        UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging::*},
    },
};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows};

fn read(path: &Path) -> V {
    fs::read(path)
        .ok()
        .and_then(|s| serde_json::from_slice(&s).ok())
        .unwrap_or_default()
}
fn store(path: &Path, v: &V) -> std::io::Result<()> {
    let temp = path.with_extension("new");
    fs::write(&temp, v.to_string())?;
    fs::rename(temp, path)
}
fn log(root: &Path, msg: &str) {
    use std::io::Write;
    let file = root.join("studio.log");
    if fs::metadata(&file).is_ok_and(|f| f.len() > 512000) {
        let _ = fs::rename(&file, root.join("previous.log"));
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(f, "{:?} {}", std::time::SystemTime::now(), msg);
    }
}
fn lighting_processes()->Vec<(String,u32)>{
 use windows::Win32::System::Diagnostics::ToolHelp::*;
 let mut apps=Vec::new();
 unsafe{
  if let Ok(h)=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0){
   let mut e=PROCESSENTRY32W::default();
   e.dwSize=std::mem::size_of::<PROCESSENTRY32W>() as u32;
   let mut ok=Process32FirstW(h,&mut e);
   while ok.is_ok(){
    let name=String::from_utf16_lossy(&e.szExeFile).trim_end_matches(char::from(0)).to_ascii_lowercase();
    if ["signalrgb.exe","lightingservice.exe","icue.exe","lghub.exe","rgbfusion.exe","mysticlight.exe","l-connect 3.exe","nzxt cam.exe","polychromergb.exe","ngenuity.exe","steelseriesgg.exe","razersynapse.exe","masterplusapp.exe","tt rgb plus.exe","armourycrate.exe"].contains(&name.as_str()){apps.push((name,e.th32ProcessID))}
    ok=Process32NextW(h,&mut e);
   }
   let _=CloseHandle(h);
  }
 }
 apps.sort();apps
}
fn diagnostics()->V{
 let mut apps:Vec<_>=lighting_processes().into_iter().map(|v|v.0).collect();
 apps.dedup();
 let sdk=std::env::current_exe().unwrap_or_default().with_file_name("SDK");
 let files:Vec<_>=["GLedApi.dll","MysticLight_SDK_x64.dll","LogitechLedEnginesWrapper.dll","SDKDLL.dll","huebridge_cacert.pem"].into_iter().filter(|f|sdk.join(f).is_file()).collect();
 json!({"apps":apps,"files":files,"usb":unsafe{usb::revisions()}})
}
fn command(name: &str) -> Command {
    let mut c = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32")
            .join(name),
    );
    c.creation_flags(0x08000000);
    c
}
fn startup(enabled: bool) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut c = command("reg.exe");
    c.args([
        if enabled { "add" } else { "delete" },
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "XXIIARGB",
        "/f",
    ]);
    if enabled {
        c.args(["/t", "REG_SZ", "/d", &format!("\"{}\"", exe.display())]);
    }
    c.status().is_ok_and(|s| s.success())
}
unsafe fn foreground() -> Option<String> {
    let mut pid = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = [0; 1024];
    let mut n = 1024;
    let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
    let _ = CloseHandle(h);
    r.ok()?;
    Some(
        String::from_utf16_lossy(&buf[..n as usize])
            .rsplit('\\')
            .next()?
            .to_lowercase(),
    )
}
unsafe fn screen() -> V {
    let mut grid = Vec::with_capacity(40);
    let dc = GetDC(None);
    let mut rgb = [0u32; 3];
    let mut n = 0;
    let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
    for j in 0..5 {
        for i in 0..8 {
            let col = GetPixel(dc, w * (2 * i + 1) / 16, h * (2 * j + 1) / 10).0;
            grid.push(if col == u32::MAX {
                [0u8; 3]
            } else {
                [col as u8, (col >> 8) as u8, (col >> 16) as u8]
            });
            if col != u32::MAX {
                n += 1;
                for c in 0..3 {
                    rgb[c] += (col >> (c * 8)) & 255;
                }
            }
        }
    }
    ReleaseDC(None, dc);
    json!({"grid":grid,"avg":rgb.map(|v| (v / n.max(1)) as u8)})
}
fn sensors(tx: std::sync::mpsc::Receiver<()>, output: Arc<Mutex<V>>) {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;
    // Keep a single query host for the lifetime of an active temperature or RPM layer.
    let Ok(mut proc)=command(r"WindowsPowerShell\v1.0\powershell.exe").args(["-NoLogo","-NoProfile","-NonInteractive","-Command",r#"
$ErrorActionPreference='SilentlyContinue'
while ($null -ne [Console]::ReadLine()) {
$s=Get-CimInstance -Namespace root/LibreHardwareMonitor -ClassName Sensor -Filter "SensorType='Temperature' OR SensorType='Fan'" -OperationTimeoutSec 4
$t=$s|Where-Object SensorType -eq Temperature
$r=@{cpu=($t|Where-Object Identifier -match 'cpu'|Measure-Object Value -Maximum).Maximum;gpu=($t|Where-Object Identifier -match 'gpu'|Measure-Object Value -Maximum).Maximum;rpm=($s|Where-Object SensorType -eq Fan|Measure-Object Value -Maximum).Maximum}
[Console]::WriteLine(($r|ConvertTo-Json -Compress))
}"#]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else{return};
    let mut input = proc.stdin.take().unwrap();
    let mut stream = BufReader::new(proc.stdout.take().unwrap());
    while tx.recv().is_ok() {
        let mut line = String::new();
        if input.write_all(b"go\n").is_err() || stream.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        *output.lock().unwrap() = serde_json::from_str(&line).unwrap_or_default()
    }
    drop(input);
    let _ = proc.wait();
}
fn battery() -> Option<u8> {
    use windows::Win32::System::Power::*;
    let mut value = SYSTEM_POWER_STATUS::default();
    unsafe {
        GetSystemPowerStatus(&mut value).ok()?;
    }
    (value.BatteryLifePercent <= 100).then_some(value.BatteryLifePercent)
}
unsafe fn cursor() -> [f64; 2] {
    let mut p = windows::Win32::Foundation::POINT::default();
    let _ = GetCursorPos(&mut p);
    [
        p.x as f64 / GetSystemMetrics(SM_CXSCREEN).max(1) as f64,
        p.y as f64 / GetSystemMetrics(SM_CYSCREEN).max(1) as f64,
    ]
}
fn configure(addons:&[&str;9],hub: &Shared, v: &V, offline: bool, workers:&mut Vec<std::thread::JoinHandle<()>>) {
    if offline {
        return;
    }
    let mut h = hub.lock().unwrap();
    let usb = usb::Config {
        direct: v["usb"] == true,
        counts: std::array::from_fn(|i| {
            v["counts"][i]
                .as_u64()
                .filter(|&n| n <= 80)
                .map(|n| n as u8)
        }),
    };
    let en = std::array::from_fn(|i| v["live"] == true && v["vendors"][i] == true);
    let ext = v["extended"] == true;
    let usb_only = v["usbOnly"] == true;
    // Keep Aura and iCUE connected while the user edits Razer port sizes.
    if v["scan"] == true {
        h.rev = h.rev.wrapping_add(1);
        h.frame = Some(Default::default());
        h.detected = None;
    } else if h.usb_only != usb_only || h.usb != usb || ext != h.extended || en[0] != h.enabled[0] {
        h.razer_rev = h.razer_rev.wrapping_add(1);
        h.detected = None;
    }
    h.usb_only = usb_only;
    h.usb = usb;
    h.enabled = en;
    workers.retain(|handle| !handle.is_finished());
    for (i,key) in ["fusionHz","msiHz","logiHz","winHz","steelHz","wledHz","goveeHz","hueHz","cmHz"].iter().enumerate(){
        let x=&mut h.extra[i];
        x.enabled=addons[i]=="installed" && v["adapterRevision"]==1 && v["live"]==true && v["vendors"][3+i]==true;
        x.keyboard=i==2 && v["logiKeyboard"]==true;
        x.rate=v[*key].as_u64().unwrap_or(if i==1{10}else{0}).min(60); if i==0{x.rate=x.rate.clamp(5,10);}
        if i==4{x.rate=5;} if i==6||i==7{x.rate=2;}
        if x.enabled && !x.running{
            x.running=true;
            workers.push(crate::extra::start(i,hub.clone()));
        }
    }
    h.extended = ext;
    h.retry = v["retry"] == true;
    h.rates = ["razerHz", "auraHz", "cueHz"].map(|k| v[k].as_u64().unwrap_or_default().min(60));
    h.fps = v["fps"].as_u64().unwrap_or(20).clamp(5, 60);
}
fn frame(hub: &Shared, v: &V) {
    let mut h = hub.lock().unwrap();
    let mut f = std::collections::HashMap::new();
    for map in h.maps.iter().chain(h.extra.iter().map(|x|&x.maps)).flat_map(|m| m.iter()) {
        if let Some(arr) = v[&map.key].as_array().filter(|a| a.len() == map.pts.len()) {
            let colors = arr
                .iter()
                .map(|v| {
                    let [_, r, g, b] = (v.as_u64().unwrap_or(0) as u32).to_be_bytes();
                    [r, g, b]
                })
                .collect::<Vec<_>>();
            f.insert(map.key.clone(), colors);
        }
    }
    if h.frame.as_ref().is_none_or(|p| **p != f) {
        h.frame = Some(Arc::new(f))
    }
}
fn status(hub: &Shared) -> V {
    let h = hub.lock().unwrap();
    let mut outputs = vec![];
    for (i, list) in h.maps.iter().chain(h.extra.iter().map(|x|&x.maps)).enumerate() {
        for (j, m) in list.iter().enumerate() {
            outputs.push(json!({"key":m.key,"name":m.name,"vendor":i,"index":j,"n":m.pts.len(),"kind":m.kind}));
        }
    }
    let states:Vec<_>=h.status.iter().chain(h.extra.iter().map(|x|&x.status)).collect();
    json!({"outputs":outputs,"status":states,"counts":h.detected})
}
// Loopback-only IPC; no heartbeat or command files.
fn deck_server(state: Arc<Mutex<V>>, proxy: tao::event_loop::EventLoopProxy<String>) {
    std::thread::spawn(move || {
        let Ok(server) = tiny_http::Server::http("127.0.0.1:18766") else {
            return;
        };
        for mut req in server.incoming_requests() {
            // One-way light telemetry only. Never accept profiles, paths or executable commands.
            if req.url() == "/signal" {
                use std::io::Read;
                let nui = req.headers().iter().any(|h| {
                    h.field.equiv("Origin") && h.value.as_str() == "https://cfx-nui-xxii_lights"
                });
                let local = req.headers().iter().all(|h| !h.field.equiv("Origin"))
                    && req
                        .headers()
                        .iter()
                        .any(|h| h.field.equiv("X-XXII-Signal") && h.value.as_str() == "1");
                let mut body = String::new();
                let good = (local || nui)
                    && req.method() == &tiny_http::Method::Post
                    && req.body_length().is_some_and(|s| s <= 256)
                    && req.as_reader().take(257).read_to_string(&mut body).is_ok()
                    && body.len() <= 256;
                let v: V = serde_json::from_str(&body).unwrap_or_default();
                let source = v["source"].as_str().unwrap_or("");
                let valid = good
                    && [
                        "FiveM",
                        "Discord",
                        "OBS",
                        "Galaxy Clips",
                        "Windows",
                        "Spotify",
                    ]
                    .contains(&source)
                    && (!nui || source == "FiveM")
                    && v["rgb"].as_array().is_some_and(|c| {
                        c.len() == 3 && c.iter().all(|x| x.as_u64().is_some_and(|x| x <= 255))
                    });
                if valid {
                    let msg = json!({"source":source,"rgb":v["rgb"],"duration":v["duration"].as_f64().unwrap_or(1.).clamp(0.05,60.),"level":v["level"].as_f64().unwrap_or(1.).clamp(0.,1.)});
                    let _ = proxy.send_event(json!({"cmd":"signal","data":msg}).to_string());
                }
                let _ = req.respond(tiny_http::Response::empty(if valid { 204 } else { 400 }));
                continue;
            }
            let trusted = !req.headers().iter().any(|h| h.field.equiv("Origin"))
                && req
                    .headers()
                    .iter()
                    .any(|h| h.field.equiv("X-XXII-Deck") && h.value.as_str() == "1");
            if !trusted {
                let _ = req.respond(tiny_http::Response::empty(403));
                continue;
            }
            if req.method() == &tiny_http::Method::Get && req.url() == "/state" {
                let body = state.lock().unwrap().to_string();
                let _ = req.respond(tiny_http::Response::from_string(body));
            } else if req.method() == &tiny_http::Method::Post && req.url() == "/command" {
                let mut body = String::new();
                use std::io::Read;
                let ok = req.body_length().is_some_and(|n| n <= 128)
                    && req.as_reader().take(129).read_to_string(&mut body).is_ok()
                    && !body.is_empty()
                    && body.len() <= 128
                    && body.bytes().all(|b| b.is_ascii_alphanumeric() || b == b':')
                    && proxy
                        .send_event(json!({"cmd":"deckCommand","data":body}).to_string())
                        .is_ok();
                let _ = req.respond(tiny_http::Response::empty(if ok { 200 } else { 400 }));
            } else {
                let _ = req.respond(tiny_http::Response::empty(404));
            }
        }
    });
}
pub fn run() {
    let offline = std::env::args().any(|a| a == "--preview");
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join(if offline {
        "XXII-ARGB-Preview"
    } else {
        "XXII-ARGB"
    });
    let _ = fs::create_dir_all(&root);
    let file = root.join("studio.json");
    let mut project = read(&file);
    let legacy = if project.is_null() {
        fs::read_to_string(root.join("scenes.txt")).unwrap_or_default()
    } else {
        String::new()
    };
    let mut persisted = project.clone();
    let mut backed_up = false;
    let mut save_project = move |path: &Path, data: &V| -> bool {
        if *data == persisted {
            return true;
        }
        if !backed_up && persisted["schema"] == 1 {
            if store(&path.with_file_name("studio.previous.json"), &persisted).is_err() {
                return false;
            }
            backed_up = true;
        }
        if store(path, data).is_err() {
            return false;
        }
        persisted = data.clone();
        true
    };
    let hub = Shared::default();
    hub.lock().unwrap().frame = Some(Default::default());
    let clock = Instant::now();
    let event_loop = tao::event_loop::EventLoopBuilder::<String>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let addon_proxy=event_loop.create_proxy();
    let mut addons=crate::addons::states();
    let mut busy=false;
    let update_proxy = event_loop.create_proxy();
    let deck_state = Arc::new(Mutex::new(V::Null));
    if !offline {
        deck_server(deck_state.clone(), event_loop.create_proxy());
    }
    let (mut width, mut height) = (1380.0f64, 840.0f64);
    if let Some(m) = event_loop.primary_monitor() {
        let s = m.size().to_logical::<f64>(m.scale_factor());
        width = width.min(s.width * 0.94);
        height = height.min(s.height * 0.86);
    }
    let app_icon =
        |size| WindowIcon::from_resource(super::APP_ICON, Some(PhysicalSize::new(size, size))).ok();
    let window = WindowBuilder::new()
        .with_window_icon(app_icon(32))
        .with_taskbar_icon(app_icon(64))
        .with_title(if offline {
            "XXII ARGB   /   Offline preview"
        } else {
            "XXII ARGB Studio"
        })
        .with_theme(Some(Theme::Dark))
        .with_inner_size(LogicalSize::new(width, height))
        .with_min_inner_size(LogicalSize::new(780, 520))
        .build(&event_loop)
        .unwrap();
    let menu = Menu::new();
    for (id, label) in [
        ("open", "Open XXII"),
        ("alltoggle", "Toggle All Lights"),
        ("toggle", "Toggle PC Lights"),
        ("backlighttoggle", "Toggle PC Backlight"),
        ("quit", "Exit"),
    ] {
        let _ = menu.append(&MenuItem::with_id(id, label, true, None));
    }
    let tray = Icon::from_resource(super::APP_ICON, Some((32, 32)))
        .ok()
        .and_then(|icon| {
            TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_tooltip("XXII ARGB")
                .with_icon(icon)
                .build()
                .ok()
        });

    let extra = if project["settings"]["disableGpu"] == true {
        "--disable-gpu --disable-background-timer-throttling"
    } else {
        "--disable-background-timer-throttling"
    };
    let browser_args=format!("{extra} --disable-gpu-shader-disk-cache --disable-background-networking --disk-cache-size=1 --media-cache-size=1 --disable-logging");
    let open_editor = move |window: &tao::window::Window, root: &Path| {
        let proxy = proxy.clone();
        let mut context = WebContext::new(Some(root.join("WebView")));
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_incognito(true)
            .with_additional_browser_args(browser_args.clone())
            .with_html(include_str!("../studio-ui/index.html"))
            .with_navigation_handler(|s| s == "about:blank" || s.starts_with("data:text/html"))
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |r| {
                if r.body().len() < 16000000 {
                    let _ = proxy.send_event(r.body().clone());
                }
            })
            .build(window)?;
        Ok::<_, wry::Error>((view, context))
    };
    let view = open_editor(&window, &root);

    let view = match view {
        Ok(v) => v,
        Err(e) => {
            log(&root, &format!("WebView2 error {e}"));
            drop(tray);
            drop(window);
            drop(event_loop);
            unsafe {
                let _ = MessageBoxW(None,windows::core::w!("The editor could not start. Install or repair Microsoft Edge WebView2 Runtime and reopen XXII. For the old editor use Classic.cmd. Hardware control is paused."),windows::core::w!("XXII ARGB"),MB_ICONERROR);
            };
            return;
        }
    };
    let mut workers = vec![];
    if !offline {
        for n in 0..3 {
            workers.push(worker(n, hub.clone(), clock));
        }
    }
    let mut ready = false;
    let mut prefs = V::Null;
    let mut tray_settings =
        crate::tray_settings::TraySettings::read(&project["settings"], tray.is_some() && !offline);
    let mut next = clock;
    let mut slow = clock;
    let mut prev = V::Null;
    let mut hot = false;
    let mut audio = None;
    let mut sample = V::Null;

    let thermal = Arc::new(Mutex::new(V::Null));
    let mut therm_at = clock;
    let mut sensor_tx: Option<std::sync::mpsc::SyncSender<()>> = None;
    let mut screen_at = clock;
    let mut pending = None;

    let mut hw = if offline {
        vec![]
    } else {
        unsafe { usb::models() }
    };
    let watcher = if offline {
        None
    } else {
        usb::changes::Watch::start()
    };
    let mut devices_at = clock + Duration::from_secs(60);
    let mut hotplug = false;
    let mut room = (!offline).then(|| crate::room::Room::new(&root));
    let editor = std::cell::RefCell::new(Some(view));
    let inbox = std::cell::RefCell::new(Vec::<V>::new());
    let mut engine: Option<crate::worker::Worker> = None;
    let mut meter = crate::performance::Meter::default();
    let mut first_open = true;
    let mut active = 0usize;
    let mut last_visible = None;
    let mut sleep_requested = false;
    let mut due = clock;
    let mut budget = Duration::ZERO;
    let mut last_tick=std::time::SystemTime::now();
    let mut idle=false;
    let mut last_fg=None;
    let mut fade:Option<(Instant,Pixels,V)>=None;
    let mut diagnostic_busy=false;
    let mut designing=false;
    let mut ai:Option<crate::local_ai::Owner>=None;
    let mut setup:Option<crate::local_ai::Owner>=None;
    let mut setup_id=0u64;
    let mut design_epoch=0u64;
    let mut setup_message=String::new();
    let mut watch_at=clock;
    let mut known_services=std::collections::HashMap::new();
    event_loop.run(move|event,_,control|{
 *control=ControlFlow::WaitUntil(next);
 let _keep=&tray;
 let send=|data:V|{
    if let Some((view,_))=editor.borrow().as_ref(){
       let _=view.evaluate_script(&format!("window.receive({data})"));
    }else{inbox.borrow_mut().push(data);}
 };
 let mut exit=false;
 let show=||{window.set_minimized(false);window.set_visible(true);window.set_focus();};
 match event {
 Event::WindowEvent{event:WindowEvent::CloseRequested,..}=>{
   if ready && tray_settings.close {window.set_visible(false)} else {exit=true}
 },
 Event::UserEvent(msg)=>{
 let Ok(v)=serde_json::from_str::<V>(&msg) else{return};
 match v["cmd"].as_str().unwrap_or(""){
 "sleep" if sleep_requested && (!window.is_visible()||window.is_minimized()) && v["data"]["project"]["schema"]==1=>{
    let data=&v["data"];
    let init=json!({"init":true,"active":data["active"],"project":data["project"],"hardware":status(&hub),"room":room.as_ref().map(|r|r.snapshot())});
    if let Some(runtime)=crate::worker::Worker::start(data["time"].as_f64().unwrap_or_default(),prefs["separate"]==true){
       if let Some(out)=runtime.step(&init,true){
          if project!=data["project"] {project=data["project"].clone();pending=Some(Instant::now());}
          active=data["active"].as_u64().unwrap_or_default() as usize;
          if out["frame"].is_object(){frame(&hub,&out["frame"]);}
          idle=out["idle"]==true;fade=None;last_fg=None;engine=Some(runtime);
          ai=None;design_epoch=design_epoch.wrapping_add(1);designing=false;
          editor.borrow_mut().take();
          due=Instant::now();
          meter=crate::performance::Meter::default();
       }else{log(&root,"Headless initialisation failed, keeping WebView2 active");}
    }
 },
 "recover"=>send(json!({"recovery":read(&file.with_file_name("studio.previous.json")).as_object().cloned().unwrap_or_default()})),
 "aiSetup" if !offline && engine.is_none() && setup.is_none()=>{
    if ai.is_some(){send(json!({"aiSetup":{"busy":false,"message":"Close the effect creator first."}}));return}
    let download=match v["data"].as_str(){Some("download")=>true,Some("check")=>false,_=>return};
    let owner=match crate::local_ai::Owner::new(){Ok(o)=>o,Err(e)=>{send(json!({"aiSetup":{"busy":false,"message":e}}));return}};
    let session=owner.0.clone();setup=Some(owner);setup_id=setup_id.wrapping_add(1);let token=setup_id;
    setup_message="Checking your installation…".into();
    let proxy=addon_proxy.clone();
    std::thread::spawn(move||{
      let report=|message:String,done:bool|{let _=proxy.send_event(json!({"cmd":"aiProgress","token":token,"message":message,"done":done}).to_string());};
      let result=session.setup(download,|msg|report(msg,false));
      report(result.unwrap_or_else(|e|e),true);
    });
 },
 "aiProgress" if setup.is_some() && v["token"]==setup_id=>{
    setup_message=v["message"].as_str().unwrap_or_default().to_string();
    if v["done"]==true{setup=None;}
    if engine.is_none(){send(json!({"aiSetup":{"busy":setup.is_some(),"message":setup_message}}));}
 },
 "aiCancel" if setup.is_some()=>{
    setup=None;setup_id=setup_id.wrapping_add(1);
    setup_message="Setup cancelled. Installed files are kept.".into();
    send(json!({"aiSetup":{"busy":false,"message":setup_message}}));
 },
 "aiClose"=>{ai=None;design_epoch=design_epoch.wrapping_add(1);designing=false;},
 "design" if !offline && engine.is_none()=>{
    let data=v["data"].clone();let id=data["id"].as_u64().unwrap_or_default();
    if setup.is_some()||designing{send(json!({"design":{"id":id,"error":if setup.is_some(){"Setup is running. Refresh when it finishes."}else{"Another request is still running. Wait for it to finish or use Offline."}}}));return}
    if ai.is_none(){
      match crate::local_ai::Owner::new(){Ok(owner)=>ai=Some(owner),Err(e)=>{send(json!({"design":{"id":id,"error":e}}));return}}
    }
    designing=true;
    let session=ai.as_ref().unwrap().0.clone();
    let epoch=design_epoch;
    let proxy=addon_proxy.clone();
    std::thread::spawn(move||{
       let mut res=session.port().and_then(|port|crate::designer::request(port,&data)).unwrap_or_else(|e|json!({"error":e}));
       res["id"]=V::from(id);
       let _=proxy.send_event(json!({"cmd":"designDone","epoch":epoch,"data":res}).to_string());
    });
 },
 "designDone" if v["epoch"]==design_epoch=>{designing=false;if engine.is_none(){send(json!({"design":v["data"]}));}},
 "diagnostics" if !offline && !diagnostic_busy=>{
    diagnostic_busy=true;let proxy=addon_proxy.clone();
    std::thread::spawn(move||{let _=proxy.send_event(json!({"cmd":"diagnosed","data":diagnostics()}).to_string());});
 },
 "diagnosed"=>{diagnostic_busy=false;send(json!({"diagnostics":v["data"]}));},
 "adapter" if !offline && !busy=>{
    let data=&v["data"];
    let Some(i)=data["id"].as_u64().filter(|&i|i<9).map(|i|i as usize) else{return};
    let action=data["action"].as_str().unwrap_or("").to_owned();
    let xbusy={let h=hub.lock().unwrap();h.extra[i].running || h.extra[i].enabled};
    if xbusy && !matches!(action.as_str(),"folder"|"vendor"){send(json!({"addons":addons,"adapterMessage":"Turn off this adapter and wait for it to disconnect."}));return}
    busy=true;
    let proxy=addon_proxy.clone();
    let input=data["input"].as_str().unwrap_or("").to_owned();
    std::thread::spawn(move||{
      let msg=crate::addons::change(i,&action,&input).map(str::to_owned).unwrap_or_else(|e|e);
      let _=proxy.send_event(json!({"cmd":"adapterDone","message":msg}).to_string());
    });
 },
 "adapterDone" if busy=>{busy=false;addons=crate::addons::states();send(json!({"addons":addons,"adapterMessage":v["message"]}));},
 "ready"=>{ready=true;prev=V::Null;last_visible=None;slow=Instant::now();send(json!({"init":true,"aiSetup":{"busy":setup.is_some(),"message":setup_message},"addons":addons,"sizes":crate::addons::sizes(),"addonBusy":busy,"reopened":!first_open,"active":active,"room":room.as_ref().map(|r|r.snapshot()),"offline":offline,"project":project,"legacy":legacy,"models":hw}));let start=first_open;first_open=false;if start&&project["settings"]["startMin"]==true&&!offline{if tray_settings.minimize {window.set_visible(false)}else{window.set_minimized(true)}}},
 "frame"|"save"|"config"|"status" if engine.is_some()=>{},
 "room"=>if let Some(r)=room.as_mut(){let reply=r.command(&v["data"]);send(json!({"room":r.snapshot(),"roomReply":reply}));},
 "save"=>{if v["data"]["schema"]==1 && project!=v["data"] {project=v["data"].clone();pending=Some(Instant::now()+Duration::from_millis(1500))}},
 "config"=>{prefs=v["data"].clone();tray_settings=crate::tray_settings::TraySettings::read(&prefs,tray.is_some()&&!offline);configure(&addons,&hub,&prefs,offline,&mut workers);},
 "frame" if !offline=>frame(&hub,&v["data"]),
 "status"=>{let mut state=deck_state.lock().unwrap();if *state!=v["data"]{*state=v["data"].clone();}},
 "signal" if ready && !offline && prefs["events"]==true=>send(json!({"signal":v["data"]})),
 "deckCommand" if ready && !offline=>{send(json!({"commands":[v["data"]]}));},
 "update" if !offline=>super::ui::check_updates(v["data"].as_str().unwrap_or("stable"),Some(update_proxy.clone())),
 "startup" if !offline=>{let ok=startup(v["data"]==true);send(json!({"notice":if ok{"Startup preference saved"}else{"Windows startup change failed"}}))},
 "folder"=>{let _=Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(&root).spawn();},
 "tray" if tray.is_some()=>window.set_visible(false),
 "tray"=>send(json!({"notice":"Tray icon unavailable. Studio will stay open."})),
 "quit"=>exit=true,
 _=>{}
 }
 },
 Event::MainEventsCleared if Instant::now()>=next=>{
 let now=Instant::now();
 next=now+Duration::from_millis(if ready&&prefs["gaming"]==true&&prefs["sensors"]==true{65}else if ready&&prefs["audio"]==true{24}else if ready&&prefs["sensors"]==true{48}else{100});
 if pending.is_some_and(|t|now>=t){pending=None;let saved=save_project(&file,&project);send(json!({"saved":saved}));}
 let mut commands=vec![];
 while let Ok(ev)=TrayIconEvent::receiver().try_recv(){if matches!(ev,TrayIconEvent::Click{button:MouseButton::Left,button_state:MouseButtonState::Up,..}){show()}}
 while let Ok(ev)=MenuEvent::receiver().try_recv(){match ev.id.0.as_str(){"quit"=>exit=true,"open"=>show(),id @ ("toggle"|"alltoggle"|"backlighttoggle")=>commands.push(id.to_string()),_=>{}}}
 if ready{
 if let Some(r)=room.as_mut(){if r.tick(){send(json!({"room":r.snapshot()}));}}
 if tray_settings.minimize&&window.is_visible()&&window.is_minimized(){window.set_visible(false);}

 let down=|key|unsafe{GetAsyncKeyState(key)<0};
 let combo=!offline&&prefs["hotkey"]==true&&down(17)&&down(16)&&down(121);
 if combo&&!hot{commands.push("toggle".into())}hot=combo;
 if !commands.is_empty(){send(json!({"commands":commands}))}
 if !offline && prefs["retry"]==true && last_tick.elapsed().is_ok_and(|d|d>Duration::from_secs(5)){hotplug=true;devices_at=now+Duration::from_millis(1200);}
 last_tick=std::time::SystemTime::now();
 if watcher.as_ref().is_some_and(|w|w.dirty()){hotplug=true;devices_at=now+Duration::from_millis(900);}
 if !offline && (hotplug||watcher.is_none()) && now>=devices_at{
    devices_at=now+Duration::from_secs(60);
    let found=unsafe{usb::models()};
    if hw!=found||hotplug{hw=found;send(json!({"models":hw}));if prefs["retry"]==true{let mut h=hub.lock().unwrap();h.rev=h.rev.wrapping_add(1);}}
    hotplug=false;
 }
 if !offline && now>=watch_at {
   watch_at=now+Duration::from_secs(8);
   let names=["razersynapse.exe","lightingservice.exe","icue.exe","rgbfusion.exe","mysticlight.exe","lghub.exe","","steelseriesgg.exe","","","","masterplusapp.exe"];
   let active=|i:usize|prefs["retry"]==true && prefs["live"]==true && prefs["vendors"][i]==true && !names[i].is_empty();
   if (0..names.len()).any(active) {
     let found=lighting_processes();
     let mut restart=false;
     for (i,name) in names.iter().enumerate(){
       if !active(i){known_services.remove(name);continue}
       let pid=found.iter().find(|(n,_)|n==name).map(|v|v.1);
       if let Some(previous)=known_services.insert(*name,pid){
         restart|=pid.is_some()&&pid!=previous;
       }
     }
     if restart{let mut h=hub.lock().unwrap();h.rev=h.rev.wrapping_add(1);}
   }else{known_services.clear()}
 }
 if now>=slow{

 slow=now+Duration::from_millis(700);let data=status(&hub);
 if data!=prev{if std::env::var_os("XXII_ARGB_DEBUG").is_some(){log(&root,&data["status"].to_string());}send(json!({"hardware":data}));prev=data;}
 if !offline{
 let dashboard=engine.is_none()&&window.is_visible()&&!window.is_minimized();
 let fg=if prefs["auto"]==true||dashboard{unsafe{foreground()}}else{None};
 let gamefps=if prefs["showFps"]==true||dashboard&&prefs["autoGaming"]!=false{crate::fps::foreground()}else{None};
 if prefs["showFps"]==true{send(json!({"gameFps":gamefps}))}
 if prefs["auto"]==true{if last_fg!=fg{last_fg=fg.clone();send(json!({"app":fg}))}}else{last_fg=None}
 if engine.is_none() && window.is_visible() && !window.is_minimized(){
   let linked=fg.as_deref().is_some_and(|exe|project["profiles"].as_array().is_some_and(|ps|ps.iter().any(|p|p["exe"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(exe)))));
   let game=prefs["autoGaming"]!=false&&(linked||gamefps.is_some());
   let (cpu,ram,gpu)=meter.sample();
   let ms:Vec<_>={let h=hub.lock().unwrap();h.latency.into_iter().chain(h.extra.iter().map(|x|x.latency)).collect()};
   send(json!({"stats":{"game":game,"cpu":cpu,"ram":ram,"gpu":gpu,"ms":ms}}));
 }
 }
 }
 if prefs["temp"]!=true{sensor_tx=None;}
 if !offline&&prefs["sensors"]==true{
 if prefs["audio"]==true && audio.is_none(){audio=Some(crate::loopback::Monitor::start())}
 if prefs["audio"]!=true{audio=None}
 let bands=audio.as_ref().and_then(|a|a.read());
 if prefs["temp"]==true&&now>=therm_at{
    therm_at=now+Duration::from_secs(5);
    let tx=sensor_tx.get_or_insert_with(||{let(tx,rx)=std::sync::mpsc::sync_channel(1);let v=thermal.clone();std::thread::spawn(move||sensors(rx,v));tx});
    if matches!(tx.try_send(()),Err(std::sync::mpsc::TrySendError::Disconnected(_))){sensor_tx=None;}
 }
 if prefs["screen"]==true&&now>=screen_at{sample=unsafe{screen()};screen_at=now+Duration::from_millis(200);}
 let input=prefs["input"]==true;
 let mouse=input&&(down(1)||down(2)||down(4));
 let key=input&&(8..=90).any(down);
 send(json!({"metrics":{"bands":bands,"mouse":mouse,"key":key,"screen":sample["avg"],"grid":sample["grid"],"cursor":if input{Some(unsafe{cursor()})}else{None},"battery":if prefs["battery"]==true{battery()}else{None},"temp":*thermal.lock().unwrap()}}))
 }else{audio=None}
 }
 },_=>{}
 }

 let visible=window.is_visible()&&!window.is_minimized();
 if ready && last_visible!=Some(visible){
    last_visible=Some(visible);
    sleep_requested=!visible && !offline && prefs["headless"]!=false;
    if engine.is_none(){send(json!({"visible":visible,"prepareSleep":sleep_requested}));}
 }
 if let Some(run)=engine.as_ref(){
    let now=Instant::now();
    let mut items=inbox.take();
    let wake=items.iter().any(|v|["commands","app","hardware","signal"].iter().any(|k|v.get(*k).is_some()));
    let paint=wake||(!idle||fade.is_some())&&now>=due;
    if paint{
        due=now+budget.max(Duration::from_secs_f64(1./prefs["fps"].as_f64().unwrap_or(30.).clamp(5.,60.)));
        items.push(V::Null);
    }
    if !idle||fade.is_some(){next=next.min(due);}
    *control=ControlFlow::WaitUntil(next);
    for item in items{
       let v=if item.is_null(){run.step(&json!({}),true)}else{run.step(&item,false)};
       if let Some(v)=v{
         if let Some(flag)=v["idle"].as_bool(){idle=flag;}
         if v["save"].is_object(){
           if v["save"]["on"]!=true{fade=None}
           else if project["slot"]!=v["save"]["slot"] && prefs["transition"].as_u64().unwrap_or(0)>0{
             fade=hub.lock().unwrap().frame.clone().map(|old|(now,old,V::Null));
           }
         }
         if v["frame"].is_object() {
           if let Some((_,_,target))=fade.as_mut(){*target=v["frame"].clone()}else{frame(&hub,&v["frame"])}
         }
         if v["status"].is_object(){*deck_state.lock().unwrap()=v["status"].clone();}
         if v["save"].is_object()&&project!=v["save"]{project=v["save"].clone();pending=Some(now+Duration::from_millis(1500));}
         if let Some(i)=v["active"].as_u64(){active=i as usize;}
         if let Some(flags)=v["flags"].as_object(){for (k,x) in flags{prefs[k]=x.clone();}}
         if let Some(r)=room.as_mut(){if v["room"].is_object(){r.command(&v["room"]);inbox.borrow_mut().push(json!({"room":r.snapshot()}));}}
       }else{window.set_visible(true);window.set_minimized(false);break;}
    }
    if paint{
       if let Some((start,old,target))=&fade {
         let ratio=now.duration_since(*start).as_secs_f64()*1000./prefs["transition"].as_f64().unwrap_or(1.).clamp(1.,2500.);
         if ratio>=1.{if target.is_object(){frame(&hub,target)}fade=None;}
         else if target.is_object(){
           let mut blended=target.clone();
           for (key,colors) in blended.as_object_mut().unwrap(){
             if let (Some(prev),Some(arr))=(old.get(key),colors.as_array_mut()){
               for (src,pixel) in prev.iter().zip(arr){
                 let mut bytes=(pixel.as_u64().unwrap_or_default() as u32).to_be_bytes();
                 for j in 0..3{bytes[1+j]=(src[j] as f64*(1.-ratio)+bytes[1+j] as f64*ratio).round() as u8;}
                 *pixel=V::from(u32::from_be_bytes(bytes));
               }
             }
           }
           frame(&hub,&blended);
         }
       }
       let cap=prefs["cpuBudget"].as_f64().unwrap_or(100.).clamp(5.,100.);
       budget=now.elapsed().mul_f64(100./cap).min(Duration::from_millis(250));
    }
    if visible&&!exit{
       match open_editor(&window,&root){
         Ok(view)=>{editor.replace(Some(view));engine=None;last_fg=None;fade=None;ready=false;inbox.borrow_mut().clear();sleep_requested=false;}
         Err(e)=>{log(&root,&format!("Could not reopen Studio {e}"));window.set_visible(false);}
       }
    }
 }
 if exit{ai=None;setup=None;if pending.is_some(){let _=save_project(&file,&project);}hub.lock().unwrap().quit=true;
 for job in workers.drain(..){let _=job.join();}*control=ControlFlow::Exit}
 });
}
