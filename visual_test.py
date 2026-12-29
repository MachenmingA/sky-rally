"""Pixel and simulation parity across the two game profiles and their references.

See PERF.md for the four --lab builds. A previous release compiled with --lab
can also be supplied as the last argument to check gameplay parity.
"""
from ctypes import POINTER, c_uint32, string_at
from pathlib import Path
import sys
from statistics import median
from time import perf_counter_ns

from voyage_test import (
    BOOK, CHOICE, D, ENTER, ESC, F, L, P, PARTNERS, PICK, PLAY, R, T, U,
    WEAPON_KEYS, WON, Voyage,
)


def boss_break(game):
    buf = (c_uint32 * 6)()
    game.dll.boss_break_state(buf)
    return tuple(buf)  # (parts, hp0, hp1, broken, wreck0, wreck1)


def compare(previous=None):
    hd, reference, lite, full = [Voyage(name) for name in ('hd', 'hdref', 'game', 'full')]
    for g in (hd, reference, lite, full):
        g.dll.boss_break_state.argtypes = [POINTER(c_uint32)]
    assert hd.size == reference.size == (1440, 810)
    assert lite.size == full.size == (480, 270)
    games = [hd, reference, lite, full]
    if previous:
        games.append(Voyage(str(Path(previous).resolve().with_suffix(''))))

    samples = []
    frames = 0
    exposure = 0
    kills = set()
    areas = set()
    layouts = set()
    pod_states = set()
    pod_wrecks_seen = 0

    def state():
        nonlocal exposure
        expected = hd.state_b()
        for other in games[1:]:
            actual = other.state_b()
            if vars(actual) != vars(expected):
                diff = {k: (v, vars(actual)[k]) for k, v in vars(expected).items()
                        if v != vars(actual)[k]}
                raise AssertionError((expected.tick, other.dll._name, diff))
        exposure += 1
        return expected

    def capture(label):
        nonlocal frames
        for actual, expected in ((hd, reference), (lite, full)):
            start = perf_counter_ns()
            ptr = actual.dll.image(actual.pal)
            elapsed = perf_counter_ns() - start
            if actual is hd:
                samples.append(elapsed / 1e6)
            data = string_at(ptr, actual.size[0] * actual.size[1])
            ref = expected.raw()
            if data != ref:
                ix = next(i for i, pair in enumerate(zip(data, ref)) if pair[0] != pair[1])
                y, x = divmod(ix, actual.size[0])
                raise AssertionError((label, actual.size, x, y, data[ix], ref[ix]))
            assert bytes(actual.pal) == bytes(expected.pal), (label, 'palette')
        frames += 1

    def action(key):
        for game in games:
            game.action(key)
        state()
        capture(('key', key))

    def advance(n, direction=0):
        for game in games:
            game.step(direction, 2 * n)
        return state()

    for game in games:
        game.start(auto=False, play=False, seed=912)
    capture('menu')
    for key in (BOOK, *WEAPON_KEYS, PARTNERS, WEAPON_KEYS[1], ESC, ENTER):
        action(key)
    assert advance(590).mode == CHOICE
    capture('draft')
    for key in (F, T, P):
        action(key)
    frozen = [g.raw() for g in games[:4]]
    advance(180)
    assert frozen == [g.raw() for g in games[:4]]
    action(P)

    # Exercise both branches, all final effects and all six combined weapons.
    for slot in (0, 1):
        for game in games:
            game.start(auto=False, seed=917 + slot)
        for weapon in range(6):
            for game in games:
                for _ in range(3 - game.state_b().rank[weapon]):
                    game.dll.test_card(weapon)
                game.dll.pending_card(weapon)
            for key in (PICK[0], PICK[slot]):
                action(key)
            for game in games:
                game.dll.test_card(weapon)
                game.dll.test_card(weapon)
                game.dll.pending_card(weapon)
            for key in (PICK[0], PICK[(weapon + slot) % 2]):
                action(key)
        action(T)
        for n in range(92):
            advance(13, (U, R | D, 0, L)[n // 8 % 4])
            capture(('weapons', slot, n))

    # Record every frame of all nine boss breakups. Active circling/dodging
    # clears the voyage under real Standard difficulty while hit-stop and pause
    # freeze the timeline.
    for game in games:
        game.start(seed=912)
        game.dll.sound_events()
    b = state()
    echoes = 0
    step_i = 0
    while b.mode == PLAY and b.elapsed < 145000:
        step = 1 if b.fog or (b.chief != 255 and (b.health < b.boss_hp // 3 or (b.bosses == 0 and b.health < b.boss_hp * 65 // 100) or any(boss_break(hd)[4:6]))) else 20
        key = [R, R | U, U, U | L, L, D | L, D, D | R][(step_i // (3 if step > 1 else 24)) % 8]
        b = advance(step, key)
        step_i += 1
        events = [g.dll.sound_events() for g in games[:4]]
        assert len(set(events)) == 1
        if events[0] & (1 << 14):
            echoes += 1
        breaks = [boss_break(g) for g in games[:4]]
        assert len(set(breaks)) == 1, (b.tick, breaks)
        parts, hp0, hp1, broken, w0, w1 = breaks[0]
        if b.chief != 255:
            pod_states.add(parts)
            if w0 or w1:
                pod_wrecks_seen += 1
            if parts == 3:
                assert hp0 > 0 and hp1 > 0
        areas.add(b.area)
        if b.countdown:
            layouts.add(b.layout)
        capture(('voyage', b.tick))
        if b.fog and b.bosses not in kills:
            kills.add(b.bosses)
            if b.bosses == 1:
                action(P)
                frozen = hd.raw()
                advance(60)
                assert frozen == hd.raw()
                action(P)
    assert b.mode == WON and b.bosses == len(kills) == echoes == 9
    assert boss_break(hd)[3] == 18, boss_break(hd)
    assert {0, 3}.issubset(pod_states) and (1 in pod_states or 2 in pod_states), pod_states
    assert pod_wrecks_seen > 0
    assert len(areas) == 9 and len(layouts) >= 3
    print('Matched', frames, 'frames per resolution,', exposure, 'state checks,',
          len(areas), 'seas,', len(layouts), 'strike layouts,', echoes, 'secondary blasts,',
          boss_break(hd)[3], 'pods broken (states', sorted(pod_states), 'wreck frames', pod_wrecks_seen, ').')
    print('HD lab render ms p50/p95/p99:', round(median(samples), 3),
          *(round(sorted(samples)[int(q * len(samples))], 3) for q in (.95, .99)))
    print('Final score, kills, elapsed ticks:', b.score, b.kills, b.elapsed)


if __name__ == '__main__':
    compare(sys.argv[1] if len(sys.argv) > 1 else None)
