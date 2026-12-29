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
unsafe fn screen() -> [u8; 3] {
    let dc = GetDC(None);
    let mut rgb = [0u32; 3];
    let mut n = 0;
    let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
    for i in 1..5 {
        for j in 1..4 {
            let col = GetPixel(dc, w * i / 5, h * j / 4).0;
            if col != u32::MAX {
                n += 1;
                for c in 0..3 {
                    rgb[c] += (col >> (c * 8)) & 255;
                }
            }
        }
    }
    ReleaseDC(None, dc);
    rgb.map(|v| (v / n.max(1)) as u8)
}
fn temps() -> V {
    let Ok(o)=command(r"WindowsPowerShell\v1.0\powershell.exe").args(["-NoProfile","-NonInteractive","-Command",r#"$ErrorActionPreference='Stop'
$s=Get-CimInstance -Namespace root/LibreHardwareMonitor -ClassName Sensor -Filter "SensorType='Temperature'" -OperationTimeoutSec 4
@{cpu=($s|? Identifier -match 'cpu'|Measure-Object Value -Maximum).Maximum;gpu=($s|? Identifier -match 'gpu'|Measure-Object Value -Maximum).Maximum}|ConvertTo-Json -Compress"#]).output() else{return V::Null};
    serde_json::from_slice(&o.stdout).unwrap_or_default()
}
fn configure(hub: &Shared, v: &V, offline: bool) {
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
    h.extended = ext;
    h.retry = v["retry"] == true;
    h.fps = v["fps"].as_u64().unwrap_or(20).clamp(5, 60);
}
fn frame(hub: &Shared, v: &V) {
    let mut h = hub.lock().unwrap();
    let mut f = std::collections::HashMap::new();
    for map in h.maps.iter().flat_map(|m| m.iter()) {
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
    for (i, list) in h.maps.iter().enumerate() {
        for (j, m) in list.iter().enumerate() {
            outputs.push(json!({"key":m.key,"name":m.name,"vendor":i,"index":j,"n":m.pts.len(),"kind":m.kind}));
        }
    }
    json!({"outputs":outputs,"status":h.status,"counts":h.detected})
}
// Loopback-only IPC; no heartbeat or command files.
fn deck_server(state: Arc<Mutex<V>>, proxy: tao::event_loop::EventLoopProxy<String>) {
    std::thread::spawn(move || {
        let Ok(server) = tiny_http::Server::http("127.0.0.1:18766") else {
            return;
        };
        for mut req in server.incoming_requests() {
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
    if file.is_file() {
        let _ = fs::copy(&file, root.join("studio.previous.json"));
    }
    let mut project = read(&file);
    let legacy = fs::read_to_string(root.join("scenes.txt")).unwrap_or_default();
    let hub = Shared::default();
    hub.lock().unwrap().frame = Some(Default::default());
    let clock = Instant::now();
    let event_loop = tao::event_loop::EventLoopBuilder::<String>::with_user_event().build();
    let proxy = event_loop.create_proxy();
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

    let browser_args = if project["settings"]["disableGpu"] == true {
        "--disable-gpu --disable-background-timer-throttling"
    } else {
        "--disable-background-timer-throttling"
    };
    let open_editor = move |window: &tao::window::Window, root: &Path| {
        let proxy = proxy.clone();
        let mut context = WebContext::new(Some(root.join("WebView")));
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_additional_browser_args(browser_args)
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
    let mut pending = None;

    let mut hw = if offline {
        vec![]
    } else {
        unsafe { usb::models() }
    };
    let mut devices_at = clock + Duration::from_secs(8);
    let mut room = (!offline).then(|| crate::room::Room::new(&root));
    let editor = std::cell::RefCell::new(Some(view));
    let inbox = std::cell::RefCell::new(Vec::<V>::new());
    let mut engine: Option<crate::background::Engine> = None;
    let mut meter = crate::performance::Meter::default();
    let mut first_open = true;
    let mut active = 0usize;
    let mut last_visible = None;
    let mut sleep_requested = false;
    let mut due = clock;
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
    if let Some(runtime)=crate::background::Engine::new(data["time"].as_f64().unwrap_or_default()){
       if let Some(out)=runtime.step(&init,true){
          if project!=data["project"] {project=data["project"].clone();pending=Some(Instant::now());}
          active=data["active"].as_u64().unwrap_or_default() as usize;
          if out["frame"].is_object(){frame(&hub,&out["frame"]);}
          engine=Some(runtime);
          editor.borrow_mut().take();
          due=Instant::now();
          meter=crate::performance::Meter::default();
       }else{log(&root,"Headless initialisation failed, keeping WebView2 active");}
    }
 },
 "ready"=>{ready=true;prev=V::Null;last_visible=None;slow=Instant::now();send(json!({"init":true,"reopened":!first_open,"active":active,"room":room.as_ref().map(|r|r.snapshot()),"offline":offline,"project":project,"legacy":legacy,"models":hw}));let start=first_open;first_open=false;if start&&project["settings"]["startMin"]==true&&!offline{if tray_settings.minimize {window.set_visible(false)}else{window.set_minimized(true)}}},
 "frame"|"save"|"config"|"status" if engine.is_some()=>{},
 "room"=>if let Some(r)=room.as_mut(){let reply=r.command(&v["data"]);send(json!({"room":r.snapshot(),"roomReply":reply}));},
 "save"=>{if v["data"]["schema"]==1 && project!=v["data"] {project=v["data"].clone();pending=Some(Instant::now()+Duration::from_millis(280))}},
 "config"=>{prefs=v["data"].clone();tray_settings=crate::tray_settings::TraySettings::read(&prefs,tray.is_some()&&!offline);configure(&hub,&prefs,offline);},
 "frame" if !offline=>frame(&hub,&v["data"]),
 "status"=>{let mut state=deck_state.lock().unwrap();if *state!=v["data"]{*state=v["data"].clone();}},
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
 if pending.is_some_and(|t|now>=t){pending=None;let saved=store(&file,&project).is_ok();send(json!({"saved":saved}));}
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
 if !offline && now>=devices_at{devices_at=now+Duration::from_secs(8);let found=unsafe{usb::models()};if hw!=found{hw=found;send(json!({"models":hw}));if prefs["retry"]==true{let mut h=hub.lock().unwrap();h.razer_rev=h.razer_rev.wrapping_add(1);}}}
 if now>=slow{

 slow=now+Duration::from_millis(700);let data=status(&hub);
 if data!=prev{if std::env::var_os("XXII_ARGB_DEBUG").is_some(){log(&root,&data["status"].to_string());}send(json!({"hardware":data}));prev=data;}
 if !offline{
 let fg=unsafe{foreground()};
 let gamefps=if prefs["showFps"]==true||prefs["autoGaming"]!=false{crate::fps::foreground()}else{None};
 if prefs["showFps"]==true{send(json!({"gameFps":gamefps}))}
 if prefs["auto"]==true{send(json!({"app":fg}))}
 if engine.is_none() && window.is_visible() && !window.is_minimized(){
   let linked=fg.as_deref().is_some_and(|exe|project["profiles"].as_array().is_some_and(|ps|ps.iter().any(|p|p["exe"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(exe)))));
   let game=prefs["autoGaming"]!=false&&(linked||gamefps.is_some());
   let (cpu,ram,gpu)=meter.sample();
   let ms=hub.lock().unwrap().latency;
   send(json!({"stats":{"game":game,"cpu":cpu,"ram":ram,"gpu":gpu,"ms":ms}}));
 }
 }
 }
 if !offline&&prefs["sensors"]==true{
 if prefs["audio"]==true && audio.is_none(){audio=Some(crate::loopback::Monitor::start())}
 if prefs["audio"]!=true{audio=None}
 let bands=audio.as_ref().and_then(|a|a.read());
 if prefs["temp"]==true&&now>=therm_at{therm_at=now+Duration::from_secs(10);let temp=thermal.clone();std::thread::spawn(move||{let data=temps();*temp.lock().unwrap()=data;});}
 if prefs["screen"]==true&&clock.elapsed().as_millis()%200<52{sample=json!(unsafe{screen()})}
 let input=prefs["input"]==true;
 let mouse=input&&(down(1)||down(2)||down(4));
 let key=input&&(8..=90).any(down);
 send(json!({"metrics":{"bands":bands,"mouse":mouse,"key":key,"screen":sample,"temp":*thermal.lock().unwrap()}}))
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
    let paint=now>=due;
    let mut items=inbox.take();
    if paint{
        due=now+Duration::from_secs_f64(1./prefs["fps"].as_f64().unwrap_or(30.).clamp(5.,60.));
        items.push(V::Null);
    }
    next=next.min(due);
    *control=ControlFlow::WaitUntil(next);
    for item in items{
       let v=if item.is_null(){run.step(&json!({}),true)}else{run.step(&item,false)};
       if let Some(v)=v{
         if v["frame"].is_object(){frame(&hub,&v["frame"])}
         if v["status"].is_object(){*deck_state.lock().unwrap()=v["status"].clone();}
         if v["save"].is_object()&&project!=v["save"]{project=v["save"].clone();pending=Some(now+Duration::from_millis(280));}
         if let Some(i)=v["active"].as_u64(){active=i as usize;}
         if let Some(flags)=v["flags"].as_object(){for (k,x) in flags{prefs[k]=x.clone();}}
         if let Some(r)=room.as_mut(){if v["room"].is_object(){r.command(&v["room"]);inbox.borrow_mut().push(json!({"room":r.snapshot()}));}}
       }else{window.set_visible(true);window.set_minimized(false);break;}
    }
    if visible&&!exit{
       match open_editor(&window,&root){
         Ok(view)=>{editor.replace(Some(view));engine=None;ready=false;inbox.borrow_mut().clear();sleep_requested=false;}
         Err(e)=>{log(&root,&format!("Could not reopen Studio {e}"));window.set_visible(false);}
       }
    }
 }
 if exit{if pending.is_some(){let _=store(&file,&project);}hub.lock().unwrap().quit=true;
 for job in workers.drain(..){let _=job.join();}*control=ControlFlow::Exit}
 });
}
