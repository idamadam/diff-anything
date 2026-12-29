// Array.prototype.sort as Chrome's engine does it, step for step (the merge sort that Python has too). It matters where
// a page compares things in a way that goes round in circles, such as boxes "above or left of" one another: what comes
// out then goes by which pairs are looked at.
(() => {
  const own = Array.prototype.sort;
  const sorted = (work, cmp) => {
    const runs = []; let least = 7, temp;
    const flip = (from, to) => { for (to -= 1; from < to; from += 1, to -= 1) { const held = work[from]; work[from] = work[to]; work[to] = held; } };
    // How much of what follows is in order already. What is in order backwards is turned round.
    const run = (low, high) => {
      if (low + 1 === high) return 1;
      const back = cmp(work[low + 1], work[low]) < 0;
      let at = low + 2;
      while (at < high && cmp(work[at], work[at - 1]) < 0 === back) at += 1;
      if (back) flip(low, at);
      return at - low;
    };
    const insert = (low, start, high) => {
      for (start = start === low ? start + 1 : start; start < high; start += 1) {
        const one = work[start]; let left = low, right = start;
        while (left < right) { const mid = left + ((right - left) >> 1); if (cmp(one, work[mid]) < 0) right = mid; else left = mid + 1; }
        work.copyWithin(left + 1, left, start); work[left] = one;
      }
    };
    // Where `key` goes in a run, before its equals or after them, looking further and further from `hint`.
    const gallop = (all, key, base, length, hint, after) => {
      const under = after ? (at) => cmp(key, all[base + at]) >= 0 : (at) => cmp(all[base + at], key) < 0;
      const up = under(hint), most = up ? length - hint : hint + 1;
      let last = 0, next = 1;
      while (next < most && under(up ? hint + next : hint - next) === up) { last = next; next = next * 2 + 1; }
      next = Math.min(next, most);
      [last, next] = up ? [last + hint, next + hint] : [hint - next, hint - last];
      for (last += 1; last < next;) { const mid = last + ((next - last) >> 1); if (under(mid)) last = mid + 1; else next = mid; }
      return next;
    };
    const copy = (from, at, to, dest, count) => { if (from === to) to.copyWithin(dest, at, at + count); else for (let i = 0; i < count; i += 1) to[dest + i] = from[at + i]; };
    const low = (a, many, b, more) => {
      temp = work.slice(a, a + many);
      let t = 0, to = a;
      const rest = () => copy(temp, t, work, to, many), last = () => { copy(work, b, work, to, more); work[to + more] = temp[t]; };
      work[to++] = work[b++]; if (--more === 0) return rest(); if (many === 1) return last();
      for (let need = least; ; least = need += 1) {
        for (let wonA = 0, wonB = 0; wonA < need && wonB < need;) {
          if (cmp(work[b], temp[t]) < 0) { work[to++] = work[b++]; wonB += 1; wonA = 0; if (--more === 0) return rest(); }
          else { work[to++] = temp[t++]; wonA += 1; wonB = 0; if (--many === 1) return last(); }
        }
        need += 1;
        for (let wonA = 7, wonB = 7; wonA >= 7 || wonB >= 7;) {
          least = need = Math.max(1, need - 1);
          wonA = gallop(temp, work[b], t, many, 0, true);
          if (wonA) { copy(temp, t, work, to, wonA); to += wonA; t += wonA; many -= wonA; if (many === 1) return last(); if (many === 0) return rest(); }
          work[to++] = work[b++]; if (--more === 0) return rest();
          wonB = gallop(work, temp[t], b, more, 0, false);
          if (wonB) { copy(work, b, work, to, wonB); to += wonB; b += wonB; more -= wonB; if (more === 0) return rest(); }
          work[to++] = temp[t++]; if (--many === 1) return last();
        }
      }
    };
    const high = (start, many, b, more) => {
      temp = work.slice(b, b + more);
      let to = b + more - 1, t = more - 1, a = start + many - 1;
      const rest = () => copy(temp, 0, work, to - more + 1, more), last = () => { to -= many; a -= many; copy(work, a + 1, work, to + 1, many); work[to] = temp[t]; };
      work[to--] = work[a--]; if (--many === 0) return rest(); if (more === 1) return last();
      for (let need = least; ; least = need += 1) {
        for (let wonA = 0, wonB = 0; wonA < need && wonB < need;) {
          if (cmp(temp[t], work[a]) < 0) { work[to--] = work[a--]; wonA += 1; wonB = 0; if (--many === 0) return rest(); }
          else { work[to--] = temp[t--]; wonB += 1; wonA = 0; if (--more === 1) return last(); }
        }
        need += 1;
        for (let wonA = 7, wonB = 7; wonA >= 7 || wonB >= 7;) {
          least = need = Math.max(1, need - 1);
          wonA = many - gallop(work, temp[t], start, many, many - 1, true);
          if (wonA) { to -= wonA; a -= wonA; copy(work, a + 1, work, to + 1, wonA); many -= wonA; if (many === 0) return rest(); }
          work[to--] = temp[t--]; if (--more === 1) return last();
          wonB = more - gallop(temp, work[a], 0, more, more - 1, false);
          if (wonB) { to -= wonB; t -= wonB; copy(temp, t + 1, work, to + 1, wonB); more -= wonB; if (more === 1) return last(); if (more === 0) return rest(); }
          work[to--] = work[a--]; if (--many === 0) return rest();
        }
      }
    };
    const merge = (at) => {
      let [a, many] = runs[at], [b, more] = runs[at + 1];
      runs.splice(at, 2, [a, many + more]);
      const skip = gallop(work, work[b], a, many, 0, true);
      a += skip; many -= skip; if (!many) return;
      more = gallop(work, work[a + many - 1], b, more, more - 1, false);
      if (more) (many <= more ? low : high)(a, many, b, more);
    };
    const long = (at) => runs[at][1], holds = (at) => at < 2 || long(at - 2) > long(at - 1) + long(at);
    let left = work.length, from = 0, short = left, odd = 0;
    if (left < 2) return work;
    while (short >= 64) { odd |= short & 1; short >>= 1; }
    short += odd;
    while (left) {
      let many = run(from, from + left);
      if (many < short) { const wanted = Math.min(short, left); insert(from, from + many, from + wanted); many = wanted; }
      runs.push([from, many]); from += many; left -= many;
      while (runs.length > 1) {
        let at = runs.length - 2;
        if (!holds(at + 1) || !holds(at)) { if (long(at - 1) < long(at + 1)) at -= 1; } else if (long(at) > long(at + 1)) break;
        merge(at);
      }
    }
    while (runs.length > 1) { let at = runs.length - 2; if (at > 0 && long(at - 1) < long(at + 1)) at -= 1; merge(at); }
    return work;
  };
  const sort = function (how) {
    if (how === undefined || !Array.isArray(this)) return own.call(this, how);
    if (typeof how !== "function") throw new TypeError("The comparison function must be either a function or undefined");
    const all = [], many = this.length; let none = 0;
    for (let at = 0; at < many; at += 1) if (this[at] !== undefined) all.push(this[at]); else if (at in this) none += 1;
    sorted(all, (a, b) => { const v = +how(a, b); return v === v ? v : 0; });
    for (let at = 0; at < many; at += 1) { if (at < all.length) this[at] = all[at]; else if (at < all.length + none) this[at] = undefined; else delete this[at]; }
    return this;
  };
  const put = (name, value) => { Object.defineProperty(value, "name", { value: name }); Object.defineProperty(Array.prototype, name, { value, writable: true, configurable: true, enumerable: false }); };
  put("sort", sort);
  put("toSorted", function (how) { return sort.call(Array.from(this), how); });
})();
