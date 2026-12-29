import { money, date, candles, equity, sealed } from './draw.js'

const el = (id) => document.getElementById(id)
const main = el('main')
let symbol = 'DEMO',
  data,
  pos = 24,
  fit = 0,
  section = 'forward',
  day = '2024-01-02'
let locked = false,
  final,
  order,
  offered = 40,
  ahead = 0,
  serial = 0
const tag = (value, tone = '') => `<span class="tag ${tone}">${value}</span>`
const rows = (list) =>
  '<dl>' +
  list
    .map(
      ([label, value, tone]) =>
        `<div><dt>${label}</dt><dd class="${tone || ''}">${value}</dd></div>`,
    )
    .join('') +
  '</dl>'
const tone = (value) => (value < 100000 ? 'bad' : 'good')
const metric = (label, value, color = '') =>
  `<div><span class="help">${label}</span><b class="${color}">${value}</b></div>`
const head = (
  label,
  title,
  right,
  note = '',
) => `<div class="line"><div><div class="eyebrow">${label}</div>
  <h1>${title}</h1>${note ? '<p class="sub">' + note + '</p>' : ''}</div>${right}</div>`
const view = () => location.hash.slice(1) || 'replay'
function fail(err) {
  el('error').textContent = err.message
  el('error').hidden = false
  main.setAttribute('aria-busy', 'false')
}
async function get(path) {
  const response = await fetch(path)
  const json = await response.json()
  if (!response.ok) throw Error(json.error || 'Local data unavailable')
  return json
}
function source() {
  return `<div class="tools">${tag(data.source === 'Synthetic' ? 'Simulated' : 'Yahoo · local copy', 'gold')}
   <select id="symbol" aria-label="Price feed">
   ${[
     'DEMO',
     'MSFT',
     'AAPL',
     'AMZN',
     'CSCO',
     'JPM',
     'IBM',
     'V',
     'TRV',
     'HD',
     'UNH',
     'KO',
     'INTC',
   ]
     .map((s) => `<option ${s === symbol ? 'selected' : ''}>${s}</option>`)
     .join('')}
   </select></div>`
}
function footnote() {
  return `<p class="note">${
    data.source === 'Synthetic'
      ? 'DEMO uses invented candles. Run <code>cargo run -- fetch MSFT</code> to explore a local Yahoo copy.'
      : 'Unofficial Yahoo Finance feed · Fetched ' +
        new Date(data.fetchedAt).toISOString().slice(0, 10) +
        ' · Excludes ' +
        data.dividends +
        ' dividend events.'
  }
    Price only. Costs are modeled.</p>`
}
function replay() {
  main.innerHTML =
    head('One share · Daily candles', 'Market replay', source()) +
    `<div class="grid">
    <section class="surface">
      <div class="line"><h2 id="day"></h2><div class="legend" style="margin:0"><span class="gold">5-day average</span></div></div>
      <div class="quote" id="quote"></div>
      <div id="chart" class="chartbox"></div>
      <div class="track"><button id="prev" aria-label="Previous session">←</button>
        <input type="range" min="0" max="199" id="scrub" aria-label="Session">
        <span class="data" id="count"></span>
        <button id="next" class="primary">Next open →</button></div>
    </section><aside class="surface tape" id="detail"></aside></div>` +
    footnote()
  el('scrub').oninput = (e) => {
    pos = +e.target.value
    price()
  }
  el('prev').onclick = () => {
    pos--
    price()
  }
  el('next').onclick = () => {
    pos++
    price()
  }
  price()
}
function price() {
  pos = Math.max(0, Math.min(199, pos))
  const bar = data.bars[pos],
    row = data.account[pos],
    trade = row.trade,
    signal = data.decisions[pos]
  el('day').textContent = symbol + '  /  ' + date(bar.day) + ', 2024'
  el('quote').innerHTML =
    ['open', 'high', 'low', 'close']
      .map(
        (s) =>
          `<span>${s[0].toUpperCase() + s.slice(1)}<b>${bar[s].toFixed(2)}</b></span>`,
      )
      .join('') + `<span>Vol<b>${bar.volume.toLocaleString()}</b></span>`
  el('chart').innerHTML = candles(data, pos)
  el('count').textContent = pos + 1 + ' / 200'
  el('scrub').value = pos
  el('prev').disabled = pos === 0
  el('next').disabled = pos === 199
  const wish =
    signal.target === null
      ? 'Warming up'
      : signal.target === row.shares
        ? row.shares
          ? 'Keep one share'
          : 'Stay in cash'
        : signal.target
          ? 'Buy one share'
          : 'Sell one share'
  el('detail').innerHTML = `<div><div class="eyebrow">Account at close</div>
   <div class="total">${money(row.equity)}</div>
   <div class="help">Started with $1,000.00</div><hr>
   ${rows([
     ['Cash', money(row.cash)],
     ['Shares held', row.shares],
     ['Trade fee', money(trade?.charged ?? 0)],
   ])}
   </div><div class="receipt"><div>
   <div class="eyebrow">This morning</div>
   ${rows([
     ['Decision', row.plan ? date(row.plan.decided) : '—'],
     [
       'Fill',
       trade ? trade.side.toUpperCase() + ' ' + money(trade.price) : 'No trade',
       trade ? (trade.side === 'buy' ? 'good' : 'bad') : '',
     ],
   ])}
   <hr><div class="eyebrow">Next open</div><h2>${wish}</h2>
   <p class="help">Closing average ${signal.average === null ? 'pending' : '$' + signal.average.toFixed(2)}. Next price hidden.</p></div></div>`
}
function roster(result) {
  const dates = [
    '2024-01-02',
    '2024-02-23',
    '2024-02-26',
    '2024-11-07',
    '2024-11-08',
    '2024-12-31',
  ]
  const used = 30 - result.missing.length,
    { omitted, premature } = result.changes
  const select =
    '<select id="date" aria-label="Roster date">' +
    dates
      .map(
        (d) =>
          `<option value="${d}" ${d === day ? 'selected' : ''}>${date(d)}, 2024</option>`,
      )
      .join('') +
    '</select>'
  const ticks = result.roster
    .map((stock) => {
      const absent = result.missing.includes(stock.code)
      const classes = [
        absent ? 'gap' : '',
        omitted.includes(stock.code) ? 'drop' : '',
        ['AMZN', 'NVDA', 'SHW'].includes(stock.code) ? 'enter' : '',
      ].join(' ')
      return `<div class="stock ${classes}" title="${stock.name} · ${absent ? 'missing' : 'available'}"><i></i>
      <b>${stock.code}</b><span>${stock.name}</span></div>`
    })
    .join('')
  main.innerHTML =
    head('Historical membership · 2024', 'Who was in the Dow?', select) +
    `<div class="grid"><section class="surface">
      <div class="line"><h2>30 members</h2><div class="tools">${tag('Leaves later', 'bad')}${tag('Joined in 2024', 'good')}</div></div>
      <div class="companies">${ticks}</div></section>
     <aside class="surface tape"><div><div class="eyebrow">Local candle coverage</div>
      <div class="total">${used} / 30</div>
      <div class="help">${used === 30 ? 'All rows present for this day' : 'Incomplete · Check the hollow markers'}</div><hr>
      <div class="eyebrow">Using December’s list</div>
      ${rows([
        ['Missed', omitted.join(' · ') || 'None', 'bad'],
        ['Too early', premature.join(' · ') || 'None', 'gold'],
      ])}</div>
      <div class="receipt"><div><h3>Watch Walgreens</h3>
       <p class="sub">WBA left this list in February 2024. Trading ended in August 2025. Keep both events separate.</p></div></div></aside></div>
     <p class="note">Data in the local cache is checked for this date only. An empty cache leaves the historical list intact.</p>`
  el('date').onchange = (e) => {
    day = e.target.value
    refresh()
  }
}

function forward() {
  const { ledger, fits } = data.forward,
    current = fits[fit]
  const row = ledger[fit * 20],
    before = ledger[fit * 20 - 1]
  const blocks = fits
    .map(
      (f, i) =>
        `<button data-fit="${i}" class="${fit === i ? 'on' : ''}"><small>${date(f.first)}</small>${f.winner} days</button>`,
    )
    .join('')
  return `<div class="grid"><section class="surface">
    <div class="legend"><span class="good">Walk-forward</span><span class="gold">Buy and hold</span><span>Cash</span></div>
    <div class="chartbox">${equity(ledger, data.passive, fit)}</div><div class="bands">${blocks}</div>
    <p class="help">Pick a start date to inspect that morning’s refit.</p></section>
    <aside class="surface tape"><div><div class="eyebrow">Practice window</div>
    <h2>${date(current.from)} to ${date(current.through)}</h2>
    ${rows(current.ranking.map((r) => [r.window + ' days', money(r.ending), r.window === current.winner ? 'good' : '']))}</div>
    <div class="receipt"><div><div class="eyebrow">Open · ${date(row.day)}</div>
      ${rows([
        ['Window', (before?.plan.window || '—') + ' → ' + current.winner],
        ['Shares', (before?.shares || 0) + ' → ' + row.shares],
        [
          'Action',
          row.trade ? row.trade.side.toUpperCase() : 'No trade',
          'good',
        ],
      ])}
    <hr>${rows([
      ['Final equity', money(data.stats.ending)],
      [
        'Max drawdown',
        (100 * data.stats.maximumDrawdown).toFixed(2) + '%',
        'bad',
      ],
    ])}</div></div></aside></div>`
}
function folds() {
  const sample = data.folds[1]
  const facts = [
    ['Practice', sample.training],
    ['Hidden', sample.test],
    ['Overlapping', sample.purged],
    ['Waiting gap', sample.embargoed],
    ['Still leaking', sample.leaked],
  ]
  return `<div class="grid">
   <section class="surface"><div class="line"><h2>Three paths, one history</h2>${tag('195 dates', 'good')}</div>
    ${data.pairs
      .map(
        (
          p,
          i,
        ) => `<div class="line" style="padding:.75em 0"><h3>Path ${i + 1}</h3>${p.pairs
          .map(
            (pair) =>
              `<div style="display:flex;gap:7px">${[0, 1, 2, 3]
                .map(
                  (group) =>
                    `<b title="Fold ${group}" style="padding:.6em .8em;border-radius:6px;background:${pair.includes(group) ? '#ffc16d' : '#24344a'};color:${pair.includes(group) ? '#111928' : '#96a7c3'}">${group}</b>`,
                )
                .join('')}</div>`,
          )
          .join('')}
    <span class="data">${p.correct} correct</span></div>`,
      )
      .join('')}
    <hr><p class="sub">Each amber pair is held out together. We made 585 guesses using the same 195 dates. Later data can train earlier predictions here.</p></section>
   <aside class="surface"><div class="eyebrow">Single fold example</div><h2>Hide group 1</h2>${rows(facts)}
   <hr><p class="help">A one-day gap still lets two later cards read into the test. We remove them too.</p></aside></div>`
}
function search() {
  const result = data.search
  const scale = Math.max(1, ...result.trials.map((t) => Math.abs(t.cents)))
  const bars = result.trials
    .map((t) => {
      const width = (48 * Math.abs(t.cents)) / scale
      return `<div class="barline"><span>${t.name}</span><div><b class="${t.cents >= 0 ? 'good' : 'bad'}"
      style="width:${width}%;left:${t.cents >= 0 ? 50 : 50 - width}%"></b></div>
      <span class="num">${money(t.cents)}</span></div>`
    })
    .join('')
  return `<div class="grid"><section class="surface">
    <div class="line"><h2>Change in value after costs</h2>${tag('140 dates')}</div>${bars}</section>
    <aside class="surface tape"><div><div class="eyebrow">Search winner</div><h2>${result.winner}</h2>
    ${rows([
      ['Original gain', money(Math.max(...result.trials.map((t) => t.cents)))],
      ['Block size', '5 days'],
    ])}<hr></div>
    <div><div class="eyebrow">Tied or beaten</div><div class="total">${result.wins} / ${result.draws}</div>
    <p class="sub">Each draw removes the past average edge and lets all six candidates compete again.</p><hr>
    ${rows([['Search p-value', result.searchP, 'gold']])}</div></aside></div>`
}
function checks() {
  const tabs = [
    ['forward', 'Walk-forward'],
    ['folds', 'Hidden groups'],
    ['search', 'Search audit'],
  ]
  main.innerHTML =
    head('Model checks · price only', 'Validation', source()) +
    '<div class="seg" style="margin-top:1.2em">' +
    tabs
      .map(
        ([key, label]) =>
          `<button class="${key === section ? 'on' : ''}" data-section="${key}">${label}</button>`,
      )
      .join('') +
    '</div>' +
    { forward, folds, search }[section]() +
    footnote()
  document.querySelectorAll('[data-section]').forEach(
    (b) =>
      (b.onclick = () => {
        section = b.dataset.section
        paint()
      }),
  )
  document.querySelectorAll('[data-fit]').forEach(
    (b) =>
      (b.onclick = () => {
        fit = +b.dataset.fit
        paint()
      }),
  )
}
function holdout() {
  const plan = data.plan
  const top = head(
    'Last 52 sessions · New account',
    final ? 'The result' : 'The unopened test',
    source(),
  )
  const summary = rows([
    ['History ends', date(plan.through)],
    ['Fixed window', plan.window + ' days'],
    ['New cash', '$1,000.00'],
    ['Fee per order', '$0.05'],
  ])
  if (!final) {
    main.innerHTML =
      top +
      `<div class="grid">
      <section class="surface"><div class="line"><h2>October 17 – December 31</h2>${tag(locked ? 'Plan locked' : 'Unseen', 'gold')}</div>
      <div class="stamp">${sealed(locked)}</div>
      <p class="sub">We picked the best fixed setting on the earlier 140 scoring days. Predict the outcome before opening the envelope.</p></section>
      <aside class="surface tape"><div><div class="eyebrow">Selected on earlier prices</div>
      <div class="total">${money(plan.ranked[0].ending)}</div><hr>${summary}</div>
      <div class="receipt"><div><p class="help">${
        locked
          ? 'The setting is fixed. You can still record a guess before opening.'
          : 'The next price is hidden. Commit to the setting before seeing any test returns.'
      }</p>
      <button id="lock" class="primary cta">${locked ? 'Open the 52 days →' : 'Lock the setting'}</button></div></div></aside></div>` +
      footnote()
    el('lock').onclick = async () => {
      if (!locked) {
        locked = true
        paint()
        return
      }
      const picked = symbol
      try {
        el('lock').disabled = true
        const response = await get(
          '/report?symbol=' + symbol + '&open=' + plan.historyId,
        )
        if (picked === symbol) {
          final = response
          paint()
        }
      } catch (error) {
        fail(error)
        if (el('lock')) el('lock').disabled = false
      }
    }
    return
  }
  const { stats, hold, ledger, baseline } = final
  main.innerHTML =
    top +
    `<div class="grid">
    <section class="surface">
     <div class="legend"><span class="good">Locked rule</span><span class="gold">Buy and hold</span><span>Cash</span></div>
     <div class="chartbox">${equity(ledger, baseline)}</div><div class="result">
     ${metric('Locked rule', money(stats.ending), tone(stats.ending))}
     ${metric('Buy and hold', money(hold.ending), 'gold')}${metric('Cash', '$1,000.00')}</div></section>
    <aside class="surface tape"><div><div class="eyebrow">The same rule</div>${summary}<hr>
    ${rows([
      ['Fills', stats.trades],
      ['Fees', money(stats.fees)],
      ['Worst fall', (100 * stats.maximumDrawdown).toFixed(2) + '%', 'bad'],
    ])}</div>
    <div class="receipt"><div><p class="sub">Changing the rule after seeing this result spends the test. Use new observations next time.</p>
    <button id="again" class="cta">Replay the same test</button></div></div></aside></div>` +
    footnote()
  el('again').onclick = () => {
    locked = false
    final = null
    paint()
  }
}
function desk() {
  main.innerHTML =
    head(
      'Invented quote · Immediate or cancel',
      'Where did the shares go?',
      tag('No live orders', 'gold'),
    ) +
    `<div class="grid"><section class="surface">
    <div class="line"><h2>Buy 100 at $10.00</h2>${tag('One square per possible share')}</div>
    <div id="dots" class="dots"></div>
    <div class="key">
      <span class="gold">Earlier buyer</span><span class="good">Our fill</span><span>Unavailable</span>
    </div>
    <div class="quotes">
      <div><label for="supply">Shares available</label><b id="level" class="num"></b>
      <input type="range" min="0" max="100" value="${offered}" id="supply"></div>
      <div><label for="ahead">Shares ahead</label><b id="aheadLevel" class="num gold"></b>
      <input type="range" min="0" max="100" value="${ahead}" id="ahead"></div>
    </div></section>
    <aside class="surface tape"><div><div class="eyebrow">Order receipt</div>
    <div id="ticket" aria-live="polite"></div></div><div class="receipt"><div>
    <p class="help">One offer at one price. An earlier buyer gets first choice. Daily candles cannot show this queue.</p>
    <button class="primary cta" id="send">Simulate order &rarr;</button></div></div></aside></div>`
  el('supply').oninput = el('ahead').oninput = () => {
    offered = +el('supply').value
    ahead = +el('ahead').value
    order = null
    receipt()
  }
  el('send').onclick = async () => {
    const asked = offered,
      before = ahead
    try {
      const response = await get(
        '/order?available=' + asked + '&ahead=' + before,
      )
      if (view() === 'desk' && asked === offered && before === ahead) {
        order = response
        receipt()
      }
    } catch (error) {
      fail(error)
    }
  }
  receipt()
}
function receipt() {
  el('level').textContent = offered
  el('aheadLevel').textContent = ahead
  const earlier = Math.min(offered, ahead)
  el('dots').innerHTML = Array.from({ length: 100 }, (_, i) => {
    const label =
      i >= offered
        ? 'empty'
        : i < earlier
          ? 'first'
          : order
            ? 'filled'
            : 'ready'
    return `<i class="${label}"></i>`
  }).join('')
  el('ticket').innerHTML =
    `<div class="total">${order ? money(-order.cashChange || 0) : 'Pending'}</div>
    <div class="help">Amount paid, including the fee</div><hr>` +
    rows([
      ['Requested', 100],
      ['Filled', order?.filled ?? '—', 'good'],
      ['Cancelled', order?.cancelled ?? '—', 'bad'],
      ['Share price', '$10.00'],
      ['Ticket fee', order ? money(order.charged) : '—'],
    ])
}

function paint(result) {
  const key = view()
  if (key === 'roster' && !result) {
    refresh()
    return
  }
  if (key === 'roster') roster(result)
  else if (key === 'desk') desk()
  else if (key === 'book') twoPrices()
  else if (key === 'checks') checks()
  else if (key === 'holdout') holdout()
  else replay()
  if (el('symbol')) el('symbol').onchange = (e) => refresh(e.target.value)
  main.setAttribute('aria-busy', 'false')
}
async function refresh(next = symbol) {
  const id = ++serial
  el('error').hidden = true
  main.setAttribute('aria-busy', 'true')
  for (const a of document.querySelectorAll('nav a')) {
    a.classList.toggle('on', a.hash === '#' + view())
  }
  try {
    if (!data || symbol !== next) {
      const response = await get('/report?symbol=' + next)
      if (id !== serial) return
      symbol = next
      data = response
      final = null
      locked = false
    }
    const result =
      view() === 'roster' ? await get('/coverage?day=' + day) : null
    if (id === serial) paint(result)
  } catch (err) {
    if (id !== serial) return
    if (el('symbol')) el('symbol').value = symbol
    fail(err)
  }
}
window.addEventListener('hashchange', () => refresh())
window.addEventListener('keydown', (e) => {
  if (view() !== 'replay' || !data || e.target.matches('select,input')) return
  if (e.key === 'ArrowRight') el('next').click()
  if (e.key === 'ArrowLeft') el('prev').click()
})
refresh()
function twoPrices() {
  main.innerHTML =
    head(
      'Invented offers · 100 shares',
      'Can the wallet cover it?',
      tag('No live orders', 'gold'),
    ) +
    `<div class="grid"><section class="surface">
      <div class="line"><h2>Two prices, one ticket</h2>${tag('Best price first')}</div>
      <div class="shelves">
      <div><b>$10.00</b><div class="pegs">${Array.from({ length: 40 }, (_, i) => '<i class="' + (i < 25 ? 'taken' : '') + '"></i>').join('')}</div><em>40 offered · 25 ahead</em></div>
      <div><b>$10.02</b><div class="pegs" id="deep">${'<i></i>'.repeat(85)}</div><em>85 offered · 0 ahead</em></div>
      </div>
      <div class="key"><span class="gold">Spoken for</span><span class="good">Within limit</span><span>Above limit</span></div>
      <div class="quotes">
       <div><label for="limit">Limit per share</label><select id="limit"><option value="999">$9.99</option><option value="1000" selected>$10.00</option><option value="1001">$10.01</option><option value="1002">$10.02</option></select></div>
       <div><label for="cash">Cash in cents</label><input id="cash" type="number" min="0" max="99999999" step="1" value="100000" required></div>
      </div>
      <p class="sub" id="wallet"></p>
      </section>
      <aside class="surface tape"><div><div class="eyebrow">Cash check</div>
       <div id="bill" aria-live="polite"></div></div>
       <div class="receipt"><div><p class="help">One 5¢ fee if filled. Here the whole plan fails if the wallet falls short.</p><button id="preview" class="primary cta">Simulate order →</button></div></div></aside></div>`
  const limit = el('limit'),
    cash = el('cash')
  let serial = 0
  function quote(r) {
    const status = !r
      ? 'Pending'
      : r.short
        ? 'Rejected'
        : r.filled
          ? 'Filled'
          : 'No fill'
    el('bill').innerHTML =
      '<div class="total ' +
      (r?.short ? 'bad' : '') +
      '">' +
      status +
      '</div><div class="help">' +
      (r?.short ? 'Short by ' + money(r.short) : 'Buy up to 100 shares') +
      '</div><hr>' +
      rows([
        ['Planned bill', r ? money(r.bill) : '—'],
        ['Filled', r?.filled ?? '—', 'good'],
        ['Cancelled', r?.cancelled ?? '—'],
        ['Ticket fee', r ? money(r.charged) : '—'],
        ['Paid', r ? money(r.paid) : '—'],
        ['Cash left', r ? money(r.cashLeft) : '—', 'gold'],
      ])
  }
  function reset() {
    serial++
    main
      .querySelectorAll('.pegs')
      .forEach((row, i) =>
        row.classList.toggle('over', +limit.value < (i ? 1002 : 1000)),
      )
    el('wallet').textContent = cash.validity.valid
      ? 'Wallet   ' + money(+cash.value)
      : 'Enter whole cents from 0 to 99,999,999.'
    el('preview').disabled = !cash.validity.valid
    quote()
  }
  limit.onchange = cash.oninput = reset
  reset()
  el('preview').onclick = async () => {
    const request = ++serial
    try {
      const r = await get(
        '/book?limit=' + limit.value + '&cash=' + Number(cash.value),
      )
      if (request === serial && cash.isConnected) quote(r)
    } catch (e) {
      fail(e)
    }
  }
}
