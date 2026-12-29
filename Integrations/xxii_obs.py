"""OBS Studio Tools > Scripts. Local, one-way event colours only."""
import obspython as obs
from urllib.request import Request, urlopen
import json
def send():
    live=obs.obs_frontend_streaming_active()
    record=obs.obs_frontend_recording_active()
    if not (live or record): return
    data=json.dumps(dict(source="OBS",rgb=[165,35,255] if live else [255,0,30],duration=2.4)).encode()
    try:
        with urlopen(Request('http://127.0.0.1:18766/signal',data,headers={'X-XXII-Signal':'1'}),timeout=.1): pass
    except OSError: pass
def script_load(settings):
    obs.timer_add(send,1500)
def script_unload():
    obs.timer_remove(send)
