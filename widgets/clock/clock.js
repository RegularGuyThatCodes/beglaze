class DigitalClock {
    constructor() {
        this.hoursElement = document.getElementById('hours');
        this.minutesElement = document.getElementById('minutes');
        this.secondsElement = document.getElementById('seconds');
        this.dateElement = document.getElementById('date');
        this.dayElement = document.getElementById('day');
        
        this.months = [
            'January', 'February', 'March', 'April', 'May', 'June',
            'July', 'August', 'September', 'October', 'November', 'December'
        ];
        
        this.days = [
            'Sunday', 'Monday', 'Tuesday', 'Wednesday', 
            'Thursday', 'Friday', 'Saturday'
        ];
        
        this.updateTime();
        this.startClock();
    }
    
    updateTime() {
        const now = new Date();
        
        const hours = now.getHours().toString().padStart(2, '0');
        const minutes = now.getMinutes().toString().padStart(2, '0');
        const seconds = now.getSeconds().toString().padStart(2, '0');
        
        this.hoursElement.textContent = hours;
        this.minutesElement.textContent = minutes;
        this.secondsElement.textContent = seconds;
        
        const month = this.months[now.getMonth()];
        const day = now.getDate();
        const year = now.getFullYear();
        const dayName = this.days[now.getDay()];
        
        this.dateElement.textContent = `${month} ${day}, ${year}`;
        this.dayElement.textContent = dayName;
    }
    
    startClock() {
        setInterval(() => {
            this.updateTime();
        }, 1000);
    }
}

document.addEventListener('DOMContentLoaded', () => {
    new DigitalClock();
});
