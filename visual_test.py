"""Pixel and simulation parity across the two game profiles and their references.

See PERF.md for the four --lab builds. A previous release compiled with --lab
can also be supplied as the last argument to check gameplay parity.
"""
from ctypes import string_at
from pathlib import Path
import sys
from statistics import median
from time import perf_counter_ns

from voyage_test import (
    BOOK, CHOICE, D, ENTER, ESC, F, L, P, PARTNERS, PICK, PLAY, R, T, U,
    WEAPON_KEYS, WON, Voyage,
)


def compare(previous=None):
    hd, reference, lite, full = [Voyage(name) for name in ('hd', 'hdref', 'game', 'full')]
    assert hd.size == reference.size == (960, 540)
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

    # Record every frame of all nine boss breakups. No debug state injection
    # is used for this voyage. Hit-stop and pause must freeze the timeline.
    for game in games:
        game.start(seed=912)
        game.dll.sound_events()
    b = state()
    echoes = 0
    while b.mode == PLAY and b.elapsed < 145000:
        step = 1 if b.fog or (b.chief != 255 and b.health < b.boss_hp // 3) else 80
        b = advance(step)
        events = [g.dll.sound_events() for g in games[:4]]
        assert len(set(events)) == 1
        if events[0] & (1 << 14):
            echoes += 1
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
    assert len(areas) == 9 and len(layouts) >= 3
    print('Matched', frames, 'frames per resolution,', exposure, 'state checks,',
          len(areas), 'seas,', len(layouts), 'strike layouts,', echoes, 'secondary blasts.')
    print('HD lab render ms p50/p95/p99:', round(median(samples), 3),
          *(round(sorted(samples)[int(q * len(samples))], 3) for q in (.95, .99)))
    print('Final score, kills, elapsed ticks:', b.score, b.kills, b.elapsed)


if __name__ == '__main__':
    compare(sys.argv[1] if len(sys.argv) > 1 else None)
