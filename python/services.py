import json
import time
import psutil
import subprocess
import threading
from typing import Dict, List, Optional
from dataclasses import dataclass
from pathlib import Path

@dataclass
class SystemInfo:
    cpu_percent: float
    memory_percent: float
    disk_usage: float
    network_io: Dict[str, int]
    process_count: int

class SystemMonitor:
    def __init__(self):
        self.running = False
        self.data = {}
        
    def start_monitoring(self):
        self.running = True
        thread = threading.Thread(target=self._monitor_loop)
        thread.daemon = True
        thread.start()
        
    def stop_monitoring(self):
        self.running = False
        
    def _monitor_loop(self):
        while self.running:
            self.data = self._collect_system_info()
            time.sleep(1)
            
    def _collect_system_info(self) -> SystemInfo:
        cpu = psutil.cpu_percent(interval=0.1)
        memory = psutil.virtual_memory().percent
        disk = psutil.disk_usage('/').percent
        net_io = psutil.net_io_counters()._asdict()
        processes = len(psutil.pids())
        
        return SystemInfo(
            cpu_percent=cpu,
            memory_percent=memory,
            disk_usage=disk,
            network_io=net_io,
            process_count=processes
        )
        
    def get_current_data(self) -> Dict:
        if hasattr(self.data, '__dict__'):
            return self.data.__dict__
        return {}

class ProcessManager:
    @staticmethod
    def get_process_list() -> List[Dict]:
        processes = []
        for proc in psutil.process_iter(['pid', 'name', 'memory_percent', 'cpu_percent']):
            try:
                processes.append(proc.info)
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                pass
        return processes
        
    @staticmethod
    def kill_process(pid: int) -> bool:
        try:
            proc = psutil.Process(pid)
            proc.terminate()
            return True
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            return False

class WindowsRegistry:
    @staticmethod
    def get_startup_programs() -> List[Dict]:
        try:
            import winreg
            startup_programs = []
            
            keys = [
                (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run"),
                (winreg.HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Run")
            ]
            
            for hkey, subkey in keys:
                try:
                    with winreg.OpenKey(hkey, subkey) as key:
                        i = 0
                        while True:
                            try:
                                name, value, _ = winreg.EnumValue(key, i)
                                startup_programs.append({
                                    'name': name,
                                    'path': value,
                                    'location': 'HKCU' if hkey == winreg.HKEY_CURRENT_USER else 'HKLM'
                                })
                                i += 1
                            except WindowsError:
                                break
                except FileNotFoundError:
                    pass
                    
            return startup_programs
        except ImportError:
            return []

class FileWatcher:
    def __init__(self, watch_paths: List[str]):
        self.watch_paths = watch_paths
        self.callbacks = []
        self.running = False
        
    def add_callback(self, callback):
        self.callbacks.append(callback)
        
    def start_watching(self):
        self.running = True
        thread = threading.Thread(target=self._watch_loop)
        thread.daemon = True
        thread.start()
        
    def stop_watching(self):
        self.running = False
        
    def _watch_loop(self):
        file_times = {}
        
        for path in self.watch_paths:
            if Path(path).exists():
                file_times[path] = Path(path).stat().st_mtime
                
        while self.running:
            for path in self.watch_paths:
                if Path(path).exists():
                    current_time = Path(path).stat().st_mtime
                    if path not in file_times or file_times[path] != current_time:
                        file_times[path] = current_time
                        for callback in self.callbacks:
                            callback(path, 'modified')
                            
            time.sleep(0.5)

class ConfigValidator:
    @staticmethod
    def validate_grid_config(config: Dict) -> bool:
        required_fields = ['rows', 'cols', 'margin', 'padding']
        return all(field in config for field in required_fields)
        
    @staticmethod
    def validate_widget_config(config: Dict) -> bool:
        required_fields = ['name', 'type', 'position', 'size']
        return all(field in config for field in required_fields)
        
    @staticmethod
    def validate_hotkey_config(config: Dict) -> bool:
        required_fields = ['action', 'key_combination']
        return all(field in config for field in required_fields)

class BackupManager:
    def __init__(self, backup_dir: str = "backups"):
        self.backup_dir = Path(backup_dir)
        self.backup_dir.mkdir(exist_ok=True)
        
    def create_backup(self, config_data: Dict, backup_name: Optional[str] = None) -> str:
        if not backup_name:
            backup_name = f"backup_{int(time.time())}"
            
        backup_file = self.backup_dir / f"{backup_name}.json"
        
        with open(backup_file, 'w') as f:
            json.dump(config_data, f, indent=2)
            
        return str(backup_file)
        
    def restore_backup(self, backup_name: str) -> Optional[Dict]:
        backup_file = self.backup_dir / f"{backup_name}.json"
        
        if backup_file.exists():
            with open(backup_file, 'r') as f:
                return json.load(f)
        return None
        
    def list_backups(self) -> List[str]:
        return [f.stem for f in self.backup_dir.glob("*.json")]

class PerformanceProfiler:
    def __init__(self):
        self.profiles = {}
        
    def start_profile(self, name: str):
        self.profiles[name] = {
            'start_time': time.time(),
            'start_memory': psutil.Process().memory_info().rss
        }
        
    def end_profile(self, name: str) -> Optional[Dict]:
        if name not in self.profiles:
            return None
            
        profile = self.profiles[name]
        end_time = time.time()
        end_memory = psutil.Process().memory_info().rss
        
        result = {
            'duration': end_time - profile['start_time'],
            'memory_delta': end_memory - profile['start_memory'],
            'peak_memory': end_memory
        }
        
        del self.profiles[name]
        return result

class WidgetRenderer:
    def __init__(self):
        self.active_widgets = {}
        
    def render_html_widget(self, widget_id: str, html_content: str, css_content: str = "", js_content: str = "") -> bool:
        try:
            widget_html = f"""
            <!DOCTYPE html>
            <html>
            <head>
                <style>{css_content}</style>
            </head>
            <body>
                {html_content}
                <script>{js_content}</script>
            </body>
            </html>
            """
            
            widget_file = Path(f"temp/{widget_id}.html")
            widget_file.parent.mkdir(exist_ok=True)
            
            with open(widget_file, 'w', encoding='utf-8') as f:
                f.write(widget_html)
                
            self.active_widgets[widget_id] = str(widget_file)
            return True
        except Exception:
            return False
            
    def get_widget_path(self, widget_id: str) -> Optional[str]:
        return self.active_widgets.get(widget_id)
        
    def cleanup_widget(self, widget_id: str):
        if widget_id in self.active_widgets:
            widget_path = Path(self.active_widgets[widget_id])
            if widget_path.exists():
                widget_path.unlink()
            del self.active_widgets[widget_id]

class AutomationEngine:
    def __init__(self):
        self.rules = []
        self.running = False
        
    def add_rule(self, condition, action):
        self.rules.append({'condition': condition, 'action': action})
        
    def start_engine(self):
        self.running = True
        thread = threading.Thread(target=self._automation_loop)
        thread.daemon = True
        thread.start()
        
    def stop_engine(self):
        self.running = False
        
    def _automation_loop(self):
        while self.running:
            for rule in self.rules:
                try:
                    if rule['condition']():
                        rule['action']()
                except Exception:
                    pass
            time.sleep(1)

def get_system_theme() -> str:
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize") as key:
            value, _ = winreg.QueryValueEx(key, "AppsUseLightTheme")
            return "light" if value else "dark"
    except:
        return "dark"

def get_display_info() -> List[Dict]:
    try:
        import win32api
        monitors = []
        for i, monitor in enumerate(win32api.EnumDisplayMonitors()):
            monitor_info = win32api.GetMonitorInfo(monitor[0])
            monitors.append({
                'index': i,
                'primary': monitor_info['Flags'] == 1,
                'rect': monitor_info['Monitor'],
                'work_area': monitor_info['Work']
            })
        return monitors
    except ImportError:
        return [{'index': 0, 'primary': True, 'rect': (0, 0, 1920, 1080), 'work_area': (0, 0, 1920, 1040)}]

def optimize_memory():
    import gc
    gc.collect()
    
def get_network_interfaces() -> List[Dict]:
    interfaces = []
    for interface, addrs in psutil.net_if_addrs().items():
        interface_info = {'name': interface, 'addresses': []}
        for addr in addrs:
            interface_info['addresses'].append({
                'family': str(addr.family),
                'address': addr.address,
                'netmask': addr.netmask,
                'broadcast': addr.broadcast
            })
        interfaces.append(interface_info)
    return interfaces
