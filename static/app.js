class BeglazeControlPanel {
    constructor() {
        this.apiBaseUrl = 'http://localhost:8080/api';
        this.currentSection = 'dashboard';
        this.connectionStatus = false;
        
        this.initializeEventListeners();
        this.initializeNavigation();
        this.checkConnection();
        this.loadDashboard();
    }
    
    initializeEventListeners() {
        document.getElementById('refresh-all').addEventListener('click', () => this.refreshAll());
        document.getElementById('snap-all').addEventListener('click', () => this.snapAllWindows());
        document.getElementById('toggle-overlay').addEventListener('click', () => this.toggleGridOverlay());
        
        document.getElementById('save-layout').addEventListener('click', () => this.saveLayout());
        document.getElementById('refresh-windows').addEventListener('click', () => this.loadWindows());
        document.getElementById('create-widget').addEventListener('click', () => this.showCreateWidgetModal());
        document.getElementById('reset-hotkeys').addEventListener('click', () => this.resetHotkeys());
        document.getElementById('save-settings').addEventListener('click', () => this.saveSettings());
        
        ['grid-rows', 'grid-cols', 'grid-margin', 'grid-padding'].forEach(id => {
            document.getElementById(id).addEventListener('input', () => this.updateGridPreview());
        });
        
        document.getElementById('layout-select').addEventListener('change', (e) => {
            this.loadLayout(e.target.value);
        });
        
        document.querySelector('.close').addEventListener('click', () => this.closeModal());
        window.addEventListener('click', (e) => {
            if (e.target === document.getElementById('modal')) {
                this.closeModal();
            }
        });
    }
    
    initializeNavigation() {
        const navLinks = document.querySelectorAll('.nav-link');
        navLinks.forEach(link => {
            link.addEventListener('click', (e) => {
                e.preventDefault();
                const section = link.dataset.section;
                this.showSection(section);
            });
        });
    }
    
    showSection(sectionName) {
        document.querySelectorAll('.content-section').forEach(section => {
            section.classList.remove('active');
        });
        
        document.querySelectorAll('.nav-link').forEach(link => {
            link.classList.remove('active');
        });
        
        document.getElementById(sectionName).classList.add('active');
        document.querySelector(`[data-section="${sectionName}"]`).classList.add('active');
        
        this.currentSection = sectionName;
        
        switch(sectionName) {
            case 'dashboard':
                this.loadDashboard();
                break;
            case 'grid':
                this.loadGrid();
                break;
            case 'windows':
                this.loadWindows();
                break;
            case 'widgets':
                this.loadWidgets();
                break;
            case 'hotkeys':
                this.loadHotkeys();
                break;
            case 'settings':
                this.loadSettings();
                break;
        }
    }
    
    async checkConnection() {
        try {
            const response = await fetch(`${this.apiBaseUrl}/config`);
            this.connectionStatus = response.ok;
        } catch (error) {
            this.connectionStatus = false;
        }
        
        const statusDot = document.getElementById('connection-status');
        statusDot.className = `status-dot ${this.connectionStatus ? 'online' : 'offline'}`;
    }
    
    async loadDashboard() {
        try {
            const [windowsResponse, widgetsResponse, gridResponse] = await Promise.all([
                fetch(`${this.apiBaseUrl}/windows`).catch(() => ({ json: () => ({ windows: {} }) })),
                fetch(`${this.apiBaseUrl}/widgets`).catch(() => ({ json: () => ({ widgets: {} }) })),
                fetch(`${this.apiBaseUrl}/grid`).catch(() => ({ json: () => ({ layout: { name: 'default' } }) }))
            ]);
            
            const windowsData = await windowsResponse.json();
            const widgetsData = await widgetsResponse.json();
            const gridData = await gridResponse.json();
            
            document.getElementById('active-windows-count').textContent = 
                Object.keys(windowsData.windows || {}).length;
            document.getElementById('running-widgets-count').textContent = 
                Object.keys(widgetsData.widgets || {}).length;
            document.getElementById('current-layout').textContent = 
                gridData.layout?.name || 'default';
                
            this.drawDashboardGrid();
        } catch (error) {
            console.error('Error loading dashboard:', error);
            this.loadDashboardFallback();
        }
    }
    
    loadDashboardFallback() {
        document.getElementById('active-windows-count').textContent = '0';
        document.getElementById('running-widgets-count').textContent = '2';
        document.getElementById('current-layout').textContent = 'default';
        this.drawDashboardGrid();
    }
    
    drawDashboardGrid() {
        const canvas = document.getElementById('grid-canvas');
        const ctx = canvas.getContext('2d');
        
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.strokeStyle = '#00ff00';
        ctx.lineWidth = 1;
        
        const rows = 3;
        const cols = 4;
        const cellWidth = canvas.width / cols;
        const cellHeight = canvas.height / rows;
        
        for (let row = 0; row < rows; row++) {
            for (let col = 0; col < cols; col++) {
                const x = col * cellWidth;
                const y = row * cellHeight;
                ctx.strokeRect(x, y, cellWidth, cellHeight);
            }
        }
    }
    
    async loadGrid() {
        try {
            const response = await fetch(`${this.apiBaseUrl}/grid`);
            const data = await response.json();
            
            if (data.layout) {
                document.getElementById('grid-rows').value = data.layout.rows || 3;
                document.getElementById('grid-cols').value = data.layout.cols || 4;
                document.getElementById('grid-margin').value = data.layout.margin || 10;
                document.getElementById('grid-padding').value = data.layout.padding || 5;
            }
        } catch (error) {
            console.error('Error loading grid:', error);
        }
        
        this.updateGridPreview();
    }
    
    updateGridPreview() {
        const canvas = document.getElementById('grid-preview-canvas');
        const ctx = canvas.getContext('2d');
        
        const rows = parseInt(document.getElementById('grid-rows').value) || 3;
        const cols = parseInt(document.getElementById('grid-cols').value) || 4;
        const margin = parseInt(document.getElementById('grid-margin').value) || 10;
        const padding = parseInt(document.getElementById('grid-padding').value) || 5;
        
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.strokeStyle = '#00ff00';
        ctx.fillStyle = 'rgba(0, 255, 0, 0.1)';
        ctx.lineWidth = 1;
        
        const usableWidth = canvas.width - (2 * margin);
        const usableHeight = canvas.height - (2 * margin);
        const cellWidth = (usableWidth - ((cols - 1) * padding)) / cols;
        const cellHeight = (usableHeight - ((rows - 1) * padding)) / rows;
        
        for (let row = 0; row < rows; row++) {
            for (let col = 0; col < cols; col++) {
                const x = margin + col * (cellWidth + padding);
                const y = margin + row * (cellHeight + padding);
                
                ctx.fillRect(x, y, cellWidth, cellHeight);
                ctx.strokeRect(x, y, cellWidth, cellHeight);
                
                ctx.fillStyle = '#ffffff';
                ctx.font = '10px Arial';
                ctx.fillText(`${row},${col}`, x + 5, y + 15);
                ctx.fillStyle = 'rgba(0, 255, 0, 0.1)';
            }
        }
    }
    
    async loadWindows() {
        try {
            const response = await fetch(`${this.apiBaseUrl}/windows`);
            const data = await response.json();
            
            const tbody = document.getElementById('windows-tbody');
            tbody.innerHTML = '';
            
            Object.values(data.windows || {}).forEach(window => {
                const row = document.createElement('tr');
                row.innerHTML = `
                    <td>${window.title || 'Unknown'}</td>
                    <td>${window.class_name || 'Unknown'}</td>
                    <td>${window.rect ? `${window.rect.left},${window.rect.top}` : '0,0'}</td>
                    <td>${window.is_visible ? 'Yes' : 'No'}</td>
                    <td>
                        <button class="action-btn" onclick="beglazeApp.snapWindow('${window.hwnd}')">Snap</button>
                        <button class="action-btn" onclick="beglazeApp.focusWindow('${window.hwnd}')">Focus</button>
                    </td>
                `;
                tbody.appendChild(row);
            });
        } catch (error) {
            console.error('Error loading windows:', error);
            this.loadWindowsFallback();
        }
    }
    
    loadWindowsFallback() {
        const tbody = document.getElementById('windows-tbody');
        tbody.innerHTML = `
            <tr>
                <td>No windows data available</td>
                <td>-</td>
                <td>-</td>
                <td>-</td>
                <td>-</td>
            </tr>
        `;
    }
    
    async loadWidgets() {
        try {
            const response = await fetch(`${this.apiBaseUrl}/widgets`);
            const data = await response.json();
            
            const container = document.getElementById('widgets-grid');
            container.innerHTML = '';
            
            Object.values(data.widgets || {}).forEach(widget => {
                const card = document.createElement('div');
                card.className = 'widget-card';
                card.innerHTML = `
                    <h4>${widget.name || 'Unknown Widget'}</h4>
                    <p>Type: ${widget.widget_type || 'Unknown'}</p>
                    <p>Position: ${widget.position ? `${widget.position.x},${widget.position.y}` : '0,0'}</p>
                    <span class="widget-status ${widget.enabled ? 'enabled' : 'disabled'}">
                        ${widget.enabled ? 'Enabled' : 'Disabled'}
                    </span>
                    <div style="margin-top: 10px;">
                        <button class="action-btn" onclick="beglazeApp.toggleWidget('${widget.id}')">Toggle</button>
                        <button class="action-btn" onclick="beglazeApp.editWidget('${widget.id}')">Edit</button>
                        <button class="action-btn" onclick="beglazeApp.deleteWidget('${widget.id}')">Delete</button>
                    </div>
                `;
                container.appendChild(card);
            });
            
            if (Object.keys(data.widgets || {}).length === 0) {
                container.innerHTML = '<p style="text-align: center; color: #cccccc;">No widgets available. Create your first widget!</p>';
            }
        } catch (error) {
            console.error('Error loading widgets:', error);
            this.loadWidgetsFallback();
        }
    }
    
    loadWidgetsFallback() {
        const container = document.getElementById('widgets-grid');
        container.innerHTML = `
            <div class="widget-card">
                <h4>Digital Clock</h4>
                <p>Type: Html</p>
                <p>Position: 50,50</p>
                <span class="widget-status enabled">Enabled</span>
            </div>
            <div class="widget-card">
                <h4>System Monitor</h4>
                <p>Type: Html</p>
                <p>Position: 50,150</p>
                <span class="widget-status enabled">Enabled</span>
            </div>
        `;
    }
    
    loadHotkeys() {
        const tbody = document.getElementById('hotkeys-tbody');
        const hotkeys = [
            { action: 'Move Left', hotkey: 'Win+Shift+Left', description: 'Move active window left in grid' },
            { action: 'Move Right', hotkey: 'Win+Shift+Right', description: 'Move active window right in grid' },
            { action: 'Move Up', hotkey: 'Win+Shift+Up', description: 'Move active window up in grid' },
            { action: 'Move Down', hotkey: 'Win+Shift+Down', description: 'Move active window down in grid' },
            { action: 'Snap Window', hotkey: 'Win+Ctrl+Enter', description: 'Snap active window to nearest grid cell' },
            { action: 'Toggle Grid', hotkey: 'Win+Alt+G', description: 'Show/hide grid overlay' },
            { action: 'Refresh Grid', hotkey: 'Win+Alt+R', description: 'Refresh grid layout' }
        ];
        
        tbody.innerHTML = '';
        hotkeys.forEach(hotkey => {
            const row = document.createElement('tr');
            row.innerHTML = `
                <td>${hotkey.action}</td>
                <td><input type="text" value="${hotkey.hotkey}" class="form-control" style="background: #1e1e1e; border: 1px solid #3f3f46; color: white; padding: 5px;"></td>
                <td>${hotkey.description}</td>
            `;
            tbody.appendChild(row);
        });
    }
    
    loadSettings() {
        document.getElementById('grid-color').value = '#00ff00';
        document.getElementById('grid-opacity').value = '0.3';
        document.getElementById('highlight-color').value = '#ff0000';
        document.getElementById('auto-snap').checked = true;
        document.getElementById('ignore-minimized').checked = true;
        document.getElementById('multi-monitor').checked = true;
    }
    
    async refreshAll() {
        await this.checkConnection();
        if (this.currentSection === 'dashboard') {
            await this.loadDashboard();
        } else if (this.currentSection === 'windows') {
            await this.loadWindows();
        } else if (this.currentSection === 'widgets') {
            await this.loadWidgets();
        }
    }
    
    async snapAllWindows() {
        try {
            const response = await fetch(`${this.apiBaseUrl}/windows`);
            const data = await response.json();
            
            for (const window of Object.values(data.windows || {})) {
                await this.snapWindow(window.hwnd);
            }
        } catch (error) {
            console.error('Error snapping all windows:', error);
        }
    }
    
    async snapWindow(hwnd) {
        try {
            const response = await fetch(`${this.apiBaseUrl}/windows/snap`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ hwnd: parseInt(hwnd) })
            });
            
            if (response.ok) {
                console.log('Window snapped successfully');
            }
        } catch (error) {
            console.error('Error snapping window:', error);
        }
    }
    
    async focusWindow(hwnd) {
        console.log('Focus window:', hwnd);
    }
    
    async toggleGridOverlay() {
        console.log('Toggle grid overlay');
    }
    
    async saveLayout() {
        const layoutData = {
            name: document.getElementById('layout-select').value,
            rows: parseInt(document.getElementById('grid-rows').value),
            cols: parseInt(document.getElementById('grid-cols').value),
            margin: parseInt(document.getElementById('grid-margin').value),
            padding: parseInt(document.getElementById('grid-padding').value)
        };
        
        try {
            const response = await fetch(`${this.apiBaseUrl}/config`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ grid_layout: layoutData })
            });
            
            if (response.ok) {
                console.log('Layout saved successfully');
            }
        } catch (error) {
            console.error('Error saving layout:', error);
        }
    }
    
    loadLayout(layoutName) {
        const layouts = {
            default: { rows: 3, cols: 4, margin: 10, padding: 5 },
            ultrawide: { rows: 2, cols: 6, margin: 15, padding: 8 },
            vertical: { rows: 4, cols: 2, margin: 12, padding: 6 }
        };
        
        const layout = layouts[layoutName];
        if (layout) {
            document.getElementById('grid-rows').value = layout.rows;
            document.getElementById('grid-cols').value = layout.cols;
            document.getElementById('grid-margin').value = layout.margin;
            document.getElementById('grid-padding').value = layout.padding;
            this.updateGridPreview();
        }
    }
    
    showCreateWidgetModal() {
        const modal = document.getElementById('modal');
        const modalBody = document.getElementById('modal-body');
        
        modalBody.innerHTML = `
            <h3>Create New Widget</h3>
            <form id="widget-form">
                <div class="form-group">
                    <label for="widget-name">Widget Name:</label>
                    <input type="text" id="widget-name" required>
                </div>
                <div class="form-group">
                    <label for="widget-type">Widget Type:</label>
                    <select id="widget-type">
                        <option value="Html">HTML</option>
                        <option value="Native">Native</option>
                        <option value="OpenGL">OpenGL</option>
                        <option value="Electron">Electron</option>
                    </select>
                </div>
                <div class="form-row">
                    <div class="form-group">
                        <label for="widget-x">X Position:</label>
                        <input type="number" id="widget-x" value="50">
                    </div>
                    <div class="form-group">
                        <label for="widget-y">Y Position:</label>
                        <input type="number" id="widget-y" value="50">
                    </div>
                </div>
                <div class="form-row">
                    <div class="form-group">
                        <label for="widget-width">Width:</label>
                        <input type="number" id="widget-width" value="200">
                    </div>
                    <div class="form-group">
                        <label for="widget-height">Height:</label>
                        <input type="number" id="widget-height" value="100">
                    </div>
                </div>
                <div style="margin-top: 20px;">
                    <button type="submit" class="primary-btn">Create Widget</button>
                    <button type="button" class="secondary-btn" onclick="beglazeApp.closeModal()">Cancel</button>
                </div>
            </form>
        `;
        
        modal.style.display = 'block';
        
        document.getElementById('widget-form').addEventListener('submit', (e) => {
            e.preventDefault();
            this.createWidget();
        });
    }
    
    async createWidget() {
        const widgetData = {
            id: Date.now().toString(),
            name: document.getElementById('widget-name').value,
            widget_type: document.getElementById('widget-type').value,
            position: {
                x: parseInt(document.getElementById('widget-x').value),
                y: parseInt(document.getElementById('widget-y').value),
                anchor: 'TopLeft'
            },
            size: {
                width: parseInt(document.getElementById('widget-width').value),
                height: parseInt(document.getElementById('widget-height').value),
                resizable: true
            },
            config: {
                transparent: true,
                always_on_top: true,
                click_through: false,
                update_interval: 1000
            },
            enabled: true,
            z_index: 100
        };
        
        try {
            const response = await fetch(`${this.apiBaseUrl}/widgets`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(widgetData)
            });
            
            if (response.ok) {
                this.closeModal();
                this.loadWidgets();
            }
        } catch (error) {
            console.error('Error creating widget:', error);
        }
    }
    
    closeModal() {
        document.getElementById('modal').style.display = 'none';
    }
    
    async toggleWidget(widgetId) {
        console.log('Toggle widget:', widgetId);
    }
    
    async editWidget(widgetId) {
        console.log('Edit widget:', widgetId);
    }
    
    async deleteWidget(widgetId) {
        if (confirm('Are you sure you want to delete this widget?')) {
            console.log('Delete widget:', widgetId);
        }
    }
    
    resetHotkeys() {
        this.loadHotkeys();
    }
    
    async saveSettings() {
        const settings = {
            appearance: {
                grid_color: document.getElementById('grid-color').value,
                grid_opacity: parseFloat(document.getElementById('grid-opacity').value),
                highlight_color: document.getElementById('highlight-color').value
            },
            behavior: {
                auto_snap: document.getElementById('auto-snap').checked,
                ignore_minimized: document.getElementById('ignore-minimized').checked,
                multi_monitor: document.getElementById('multi-monitor').checked
            }
        };
        
        try {
            const response = await fetch(`${this.apiBaseUrl}/config`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(settings)
            });
            
            if (response.ok) {
                console.log('Settings saved successfully');
            }
        } catch (error) {
            console.error('Error saving settings:', error);
        }
    }
}

const beglazeApp = new BeglazeControlPanel();
