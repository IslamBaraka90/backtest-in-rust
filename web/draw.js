const svg = (body) =>
  '<svg class="chart" role="img" viewBox="0 0 876 370" xmlns="http://www.w3.org/2000/svg">' +
  body +
  '</svg>'
const text = (x, y, message, anchor = 'start', cls = '') =>
  `<text x="${x}" y="${y}" text-anchor="${anchor}" class="${cls}">${message}</text>`
const path = (d, stroke, width = 2) =>
  `<path d="${d}" stroke="${stroke}" stroke-width="${width}" stroke-linecap="round" fill="none" />`
const mint = '#84edce',
  coral = '#ff8294',
  gold = '#ffce83'
export const date = (day) =>
  new Date(day + 'T12:00Z').toLocaleDateString('en-US', {
    month: 'short',
    day: 'numeric',
    timeZone: 'UTC'
  })
export const money = (cents) =>
  (cents / 100).toLocaleString('en-US', { style: 'currency', currency: 'USD' })

function axes(values, days, size, extra = 0) {
  const lo = Math.min(...values),
    hi = Math.max(...values)
  const range = Math.max(hi - lo, 0.25)
  const low = lo - range * 0.1 - extra
  const high = hi + range * 0.1 + extra
  const right = innerWidth < 620 ? 710 : 765
  const x = (i) => 20 + ((right - 20) * i) / Math.max(1, size - 1)
  const y = (price) => 306 - (286 * (price - low)) / (high - low)
  let grid = ''
  for (let i = 0; i <= 4; i++) {
    const price = low + ((high - low) * i) / 4
    grid += path('M5 ' + y(price) + 'H' + (right + 10), '#2c394c', 1)
    grid += text(872, y(price) + 5, price.toFixed(2), 'end')
  }
  const step = Math.max(2, Math.ceil(size / (innerWidth < 620 ? 4 : 6)))
  days.forEach((day, i) => {
    if (i % step === 0) grid += text(x(i), 350, date(day), i ? 'middle' : 'start')
  })
  return { x, y, grid }
}

export function candles(data, index) {
  const start = Math.max(0, index - (innerWidth < 620 ? 14 : 29))
  const bars = data.bars.slice(start, index + 1)
  const mean = data.decisions.slice(start, index + 1).map((d) => d.average)
  const values = bars.flatMap((b) => [b.low, b.high]).concat(mean.filter((n) => n !== null))
  const size = Math.max(bars.length + 1, 11)
  const { x, y, grid } = axes(
    values,
    bars.map((b) => b.day),
    size
  )
  const maxVolume = Math.max(...bars.map((bar) => bar.volume), 1)
  let body = grid
  const last = x(bars.length - 1)
  body += `<rect x="${last - 16}" y="4" width="32" height="315" fill="#88ffda0d" rx="5"/>`
  body += `<path d="M${last} 5V320" stroke="#bdc8de88" stroke-dasharray="5 6"/>`
  const width = Math.min(32, (x(1) - x(0)) * 0.58)
  bars.forEach(({ open, high, low, close, volume }, i) => {
    const color = close >= open ? mint : coral,
      cx = x(i)
    const vol = (volume / maxVolume) * 37
    body += `<rect x="${cx - width / 2}" y="${315 - vol}" width="${width}" height="${vol}" fill="${color}" opacity=".19"/>`
    body += path(`M${cx} ${y(high)}V${y(low)}`, color, 1.8)
    body += `<rect x="${cx - width / 2}" y="${y(Math.max(open, close))}" width="${width}" height="${Math.max(2, Math.abs(y(open) - y(close)))}" rx="2" fill="${color}"/>`
  })
  const points = mean.map((a, i) => (a === null ? null : x(i) + ' ' + y(a))).filter(Boolean)
  if (points.length) body += path('M' + points.join(' L'), gold, 3)
  const value = bars.at(-1).close
  body += `<path d="M${last + 9} ${y(value)}H756" stroke="${mint}" stroke-dasharray="4 3"/>`
  for (let n = 0; n <= 4; n++) {
    const tick = 306 - (286 * n) / 4
    if (Math.abs(tick - y(value)) < 36) {
      body += `<rect x="753" y="${tick - 18}" width="126" height="37" fill="#101929"/>`
    }
  }
  body += `<rect x="756" y="${y(value) - 18}" width="120" height="36" rx="4" fill="${mint}"/>`
  body += text(816, y(value) + 6, value.toFixed(2), 'middle', 'price')
  return svg(body)
}

export function equity(rows, baseline, band = null) {
  const curves = [rows, baseline].map((series) => series.map((row) => row.equity / 100))
  const days = rows.map((r) => r.day)
  const { x, y, grid } = axes([1000, ...curves.flat()], days, rows.length)
  let body = grid
  if (band !== null) {
    const left = x(band * 20) - 2,
      right = x(band * 20 + 19) + 2
    body += `<rect x="${left}" y="7" width="${right - left}" height="306" fill="#82e7cb15" rx="4"/>`
    body += path('M' + left + ' 7V313', '#86eed271', 1)
  }
  body += `<path d="M6 ${y(1000)}H${x(days.length - 1) + 10}" stroke="#a6b9ce88" stroke-dasharray="4 7"/>`
  for (const j of [1, 0]) {
    const color = j ? gold : mint
    body += path(
      'M' + curves[j].map((v, i) => x(i) + ' ' + y(v)).join(' L'),
      color,
      j ? 2.6 : 3.5
    )
    body += `<circle cx="${x(rows.length - 1)}" cy="${y(curves[j].at(-1))}" r="5" fill="${color}"/>`
  }
  return svg(body)
}

export function sealed(open) {
  return `<svg viewBox="0 0 550 285" aria-label="The locked envelope">
    <defs>
      <linearGradient id="paper" x1=".5" y1="0" x2=".2" y2="1">
        <stop stop-color="#fff5de"/><stop offset="1" stop-color="#dfb978"/>
      </linearGradient>
    </defs>
    <ellipse cx="280" cy="251" rx="178" ry="14" fill="#070e17"/>
    <g transform="rotate(-5 275 145)">
    <rect x="104" y="48" rx="10" width="340" height="188" fill="#c3965e"/>
    <path d="M108 54L268 175Q274 181 280 175L442 54V233H108Z" fill="url(#paper)"/>
    <path d="M107 234L273 122 442 234Z" fill="#f4d79f"/>
    <path d="M105 50H444L284 165Q274 172 264 165Z" fill="#fff4d9"/>
    <circle cx="274" cy="155" r="42" fill="${open ? '#1b8367' : '#d03d50'}"/>
    <circle cx="274" cy="155" r="35" fill="none" stroke="#fff6dc" stroke-opacity=".45" stroke-width="2"/>
    <path d="M261 152v-8a13 13 0 0 1 26 0v${open ? -2 : 8}" stroke="#fff6dc" stroke-width="5" fill="none"/>
    <rect x="255" y="150" rx="5" width="38" height="25" fill="#fff6dc"/>
    </g></svg>`
}
