function refresh({ settings, today }) {
    const days = Math.round((Date.parse(settings.target) - Date.parse(today)) / 86400000);
    const count = `${Math.abs(days)} day${Math.abs(days) === 1 ? '' : 's'}`;
    const card = days > 0 ? `${count} until ${settings.title}`
        : days === 0 ? `Today is ${settings.title}` : `${count} since ${settings.title}`;
    return { card, storage: { lastDays: days } };
}
