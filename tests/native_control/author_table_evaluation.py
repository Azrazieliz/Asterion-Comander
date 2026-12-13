#!/usr/bin/env python3
"""Independently authored ruled-document evaluation inputs.

This draws explicit geometric specifications; it does not call or imitate the
native detector. Expected layouts are written separately from input requests.
No text/OCR, accessibility, private document, or external image evidence is used.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path


BACKGROUND = (247, 249, 246)


class Page:
    def __init__(self, width: int, height: int):
        self.width, self.height = width, height
        self.rgb = list(BACKGROUND) * (width * height)

    def rect(self, left, top, right, bottom, color):
        assert 0 <= left < right <= self.width
        assert 0 <= top < bottom <= self.height
        for y in range(top, bottom):
            for x in range(left, right):
                offset = 3 * (y * self.width + x)
                self.rgb[offset:offset + 3] = color

    def grid(self, xs, ys, thickness, color):
        for x in xs:
            self.rect(x, ys[0], x + thickness, ys[-1] + thickness, color)
        for y in ys:
            self.rect(xs[0], y, xs[-1] + thickness, y + thickness, color)

    def ink(self, rectangle):
        self.rect(*rectangle, (62, 76, 80))


def layout(xs, ys, thickness, occupied, merges=()):
    """Author cell spans from supplied drawing coordinates, with no recognition."""
    covered = set()
    cells = []
    for row, col, rowspan, colspan in merges:
        covered.update((r, c) for r in range(row, row + rowspan)
                       for c in range(col, col + colspan))
        cells.append(dict(row=row, column=col, rowSpan=rowspan, columnSpan=colspan,
                          inkPresent=(row, col) in occupied,
                          interior=[xs[col] + thickness, ys[row] + thickness,
                                    xs[col + colspan], ys[row + rowspan]]))
    for row in range(len(ys) - 1):
        for col in range(len(xs) - 1):
            if (row, col) not in covered:
                cells.append(dict(row=row, column=col, rowSpan=1, columnSpan=1,
                                  inkPresent=(row, col) in occupied,
                                  interior=[xs[col] + thickness, ys[row] + thickness,
                                            xs[col + 1], ys[row + 1]]))
    return dict(rows=len(ys) - 1, columns=len(xs) - 1,
                cells=sorted(cells, key=lambda cell: (cell['row'], cell['column'])),
                outer=[xs[0], ys[0], xs[-1] + thickness, ys[-1] + thickness])


def cases():
    result = []

    # Unequal portrait spacing, two occupied cells, 2-pixel dark blue ruling.
    p = Page(114, 152)
    xs, ys, t = [12, 43, 99], [17, 49, 82, 139], 2
    p.grid(xs, ys, t, (29, 49, 86))
    p.ink([19, 24, 34, 29])
    p.ink([54, 100, 87, 108])
    result.append(('portrait_unequal', p, {'tables': [layout(xs, ys, t, {(0, 0), (2, 1)})]}))

    # Four columns, thick cyan ruling, empty cells remain empty observations.
    p = Page(208, 116)
    xs, ys, t = [18, 46, 87, 136, 188], [16, 51, 96], 3
    p.grid(xs, ys, t, (17, 99, 112))
    p.ink([55, 24, 77, 29])
    p.ink([148, 64, 174, 76])
    result.append(('landscape_colored', p, {'tables': [layout(xs, ys, t, {(0, 1), (1, 3)})]}))

    # A rectangular horizontal merge and a separate vertical merge.
    p = Page(176, 150)
    xs, ys, t = [14, 53, 103, 156], [15, 48, 90, 132], 1
    p.grid(xs, ys, t, (33, 39, 43))
    p.rect(xs[1], ys[0] + t, xs[1] + t, ys[1], BACKGROUND)
    p.rect(xs[2] + t, ys[2], xs[3], ys[2] + t, BACKGROUND)
    p.ink([26, 26, 88, 31])
    p.ink([119, 68, 141, 103])
    merges = [(0, 0, 1, 2), (1, 2, 2, 1)]
    result.append(('rectangular_merges', p, {'tables': [layout(xs, ys, t, {(0, 0), (1, 2)}, merges)]}))

    # Two distinct tables on one page. Ordering must use visible source regions.
    p = Page(224, 142)
    x1, y1, t1 = [13, 51, 100], [18, 53, 102], 2
    x2, y2, t2 = [132, 161, 206], [31, 75, 120], 1
    p.grid(x1, y1, t1, (46, 41, 85))
    p.grid(x2, y2, t2, (85, 44, 38))
    p.ink([63, 66, 87, 73])
    p.ink([143, 42, 153, 49])
    result.append(('two_distinct_tables', p, {'tables': [layout(x1, y1, t1, {(1, 1)}),
                                                        layout(x2, y2, t2, {(0, 0)})]}))

    # An opening in the outer boundary makes a complete table assertion unsafe.
    p = Page(148, 124)
    xs, ys, t = [15, 57, 128], [14, 46, 102], 2
    p.grid(xs, ys, t, (33, 39, 43))
    p.rect(81, ys[0], 102, ys[0] + t, BACKGROUND)
    p.ink([28, 62, 41, 73])
    result.append(('open_outer_boundary', p, {'mustAbstainTable': True,
                                              'reason': 'outer border has a visible opening'}))

    # Three cells connected in an L shape cannot be one rectangular merged cell.
    p = Page(148, 124)
    xs, ys, t = [15, 57, 128], [14, 46, 102], 2
    p.grid(xs, ys, t, (33, 39, 43))
    p.rect(xs[1], ys[0] + t, xs[1] + t, ys[1], BACKGROUND)
    p.rect(xs[0] + t, ys[1], xs[1], ys[1] + t, BACKGROUND)
    result.append(('nonrectangular_merge', p, {'mustAbstainTable': True,
                                              'reason': 'missing internal segments connect an L shaped interior'}))

    # Dense paragraph-like marks have no explicit table boundaries.
    p = Page(155, 108)
    for line, width in enumerate([106, 92, 113, 81, 102]):
        p.ink([18, 15 + line * 16, 18 + width, 18 + line * 16])
    result.append(('unruled_marks', p, {'mustAbstainTable': True,
                                       'reason': 'no closed table boundary or cell ruling'}))
    return result


def encoded(value):
    return (json.dumps(value, separators=(',', ':'), sort_keys=True) + '\n').encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    inputs = args.output / 'inputs'
    expected = args.output / 'expected'
    inputs.mkdir()
    expected.mkdir()
    entries = []
    probe_inputs = []
    for index, (name, page, truth) in enumerate(cases()):
        source = dict(sourceId='independent-ruled-document-' + name, generation=71 + index,
                      capturedElapsedMs=8000, nowElapsedMs=8125, width=page.width,
                      height=page.height, nativeWidth=page.width, nativeHeight=page.height)
        request = dict(operation='perception.layout', source=source, rgb=page.rgb,
                       query=dict(kind='table_summary'))
        probe_inputs.append(dict(id=name, request=request))
        request_bytes, truth_bytes = encoded(request), encoded(truth)
        (inputs / (name + '.json')).write_bytes(request_bytes)
        (expected / (name + '.json')).write_bytes(truth_bytes)
        entries.append(dict(id=name, width=page.width, height=page.height,
                            requestSha256=hashlib.sha256(request_bytes).hexdigest(),
                            rgbSha256=hashlib.sha256(bytes(page.rgb)).hexdigest(),
                            expectedSha256=hashlib.sha256(truth_bytes).hexdigest()))
    manifest = dict(schema='asterion.control.independent-table-fixtures/1',
                    provenance='New explicit geometric drawings authored by qualification worker independently of the detector',
                    intendedUse='evaluation only; not detector fitting; no OCR or semantic text claim',
                    fixtureCount=len(entries), fixtures=entries)
    (args.output / 'manifest.json').write_bytes(encoded(manifest))
    # The probe receives only this file, never the independent expected folder.
    (args.output / 'inputs.json').write_bytes(encoded(dict(
        schema='asterion.control.independent-table-inputs/1',
        cases=sorted(probe_inputs, key=lambda row: row['id']))))
    print(json.dumps(manifest, indent=2))


if __name__ == '__main__':
    main()
