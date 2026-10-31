const counter = document.querySelector('[data-since]');

if (counter) {
    const since = Date.parse(counter.dataset.since);
    const days = counter.querySelector('[data-days]');
    const unit = counter.querySelector('[data-unit]');
    const clock = counter.querySelector('[data-clock]');
    const pad = (n) => String(n).padStart(2, '0');

    const tick = () => {
        const elapsed = Math.max(0, Math.floor((Date.now() - since) / 1000));
        const d = Math.floor(elapsed / 86400);
        const rest = elapsed % 86400;

        days.textContent = d;
        unit.textContent = d === 1 ? 'day' : 'days';
        clock.textContent = [Math.floor(rest / 3600), Math.floor((rest % 3600) / 60), rest % 60].map(pad).join(':');
    };

    tick();
    setInterval(tick, 1000);
}
