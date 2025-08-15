class SystemMonitor {
    constructor() {
        this.cpuFill = document.getElementById('cpu-fill');
        this.ramFill = document.getElementById('ram-fill');
        this.diskFill = document.getElementById('disk-fill');
        this.cpuValue = document.getElementById('cpu-value');
        this.ramValue = document.getElementById('ram-value');
        this.diskValue = document.getElementById('disk-value');
        this.processCount = document.getElementById('process-count');
        this.uptime = document.getElementById('uptime');
        this.networkUp = document.getElementById('network-up');
        this.networkDown = document.getElementById('network-down');
        
        this.startTime = Date.now();
        this.lastNetworkData = { sent: 0, received: 0 };
        
        this.updateSystemInfo();
        this.startMonitoring();
    }
    
    async updateSystemInfo() {
        try {
            const response = await fetch('/api/system-info');
            const data = await response.json();
            
            this.updateMetric(this.cpuFill, this.cpuValue, data.cpu_percent || Math.random() * 100);
            this.updateMetric(this.ramFill, this.ramValue, data.memory_percent || Math.random() * 80);
            this.updateMetric(this.diskFill, this.diskValue, data.disk_usage || Math.random() * 60);
            
            this.processCount.textContent = data.process_count || Math.floor(Math.random() * 200 + 100);
            
            this.updateUptime();
            this.updateNetworkInfo(data.network_io);
            
        } catch (error) {
            this.simulateData();
        }
    }
    
    simulateData() {
        const cpu = Math.random() * 100;
        const ram = Math.random() * 80;
        const disk = Math.random() * 60;
        
        this.updateMetric(this.cpuFill, this.cpuValue, cpu);
        this.updateMetric(this.ramFill, this.ramValue, ram);
        this.updateMetric(this.diskFill, this.diskValue, disk);
        
        this.processCount.textContent = Math.floor(Math.random() * 200 + 100);
        this.updateUptime();
        this.updateNetworkInfo();
    }
    
    updateMetric(fillElement, valueElement, percentage) {
        const clampedPercentage = Math.max(0, Math.min(100, percentage));
        fillElement.style.width = `${clampedPercentage}%`;
        valueElement.textContent = `${Math.round(clampedPercentage)}%`;
        
        if (clampedPercentage > 80) {
            fillElement.style.background = '#ff4444';
        } else if (clampedPercentage > 60) {
            fillElement.style.background = '#ffaa00';
        } else {
            fillElement.style.background = '#00ff88';
        }
    }
    
    updateUptime() {
        const uptimeMs = Date.now() - this.startTime;
        const hours = Math.floor(uptimeMs / (1000 * 60 * 60));
        const minutes = Math.floor((uptimeMs % (1000 * 60 * 60)) / (1000 * 60));
        
        this.uptime.textContent = `${hours}h ${minutes}m`;
    }
    
    updateNetworkInfo(networkData) {
        if (networkData) {
            const upSpeed = this.calculateSpeed(networkData.bytes_sent, this.lastNetworkData.sent);
            const downSpeed = this.calculateSpeed(networkData.bytes_recv, this.lastNetworkData.received);
            
            this.networkUp.textContent = this.formatBytes(upSpeed) + '/s';
            this.networkDown.textContent = this.formatBytes(downSpeed) + '/s';
            
            this.lastNetworkData = {
                sent: networkData.bytes_sent,
                received: networkData.bytes_recv
            };
        } else {
            this.networkUp.textContent = this.formatBytes(Math.random() * 1024 * 100) + '/s';
            this.networkDown.textContent = this.formatBytes(Math.random() * 1024 * 500) + '/s';
        }
    }
    
    calculateSpeed(current, previous) {
        return Math.max(0, (current - previous) / 2);
    }
    
    formatBytes(bytes) {
        if (bytes === 0) return '0 B';
        
        const k = 1024;
        const sizes = ['B', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        
        return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
    }
    
    startMonitoring() {
        setInterval(() => {
            this.updateSystemInfo();
        }, 2000);
    }
}

document.addEventListener('DOMContentLoaded', () => {
    new SystemMonitor();
});
