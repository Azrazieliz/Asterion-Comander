"""Conservative admission times for the existing native phone stream.

A read time is not a claim about physical capture time. It is the earliest
local admission of the bytes, and must never be refreshed by assembly/ACK.
"""
from collections import deque


class FrameAdmission:
    def __init__(self, clock):
        self._clock = clock
        self._generation = 0
        self._active = None

    def capture(self):
        if self._active is not None:
            return None
        return self._generation, self._clock()

    def capture_display(self):
        # A long input may continue to display pixels without making them
        # actionable. Only the exact generation can display those pixels.
        return self._generation, self._clock()

    def display_current(self, stamp):
        return stamp is not None and stamp[0] == self._generation

    def current(self, stamp):
        return (stamp is not None and self._active is None
                and stamp[0] == self._generation)

    def begin_input(self):
        if self._active is not None:
            raise RuntimeError("Input already admitted")
        self._generation += 1
        self._active = self._generation
        return self._active

    def input_current(self, ticket):
        return ticket is not None and self._active == ticket

    def end_input(self, ticket):
        if not self.input_current(ticket):
            return False
        self._generation += 1
        self._active = None
        return True


class TimedMJPEGBuffer:
    """Track read admissions across parser consumption without copying JPEGs.

    The existing parser may discard junk, trim an incomplete boundary or
    consume one complete frame. The first marker byte's admission is retained
    independently of later bytes. A new prefix in a chunk containing an old
    tail gets that chunk's own admission, not the previous frame's.
    """
    MARKER = b'--asterionframe\r\n'

    def __init__(self, parser):
        self._parser = parser
        self._buffer = bytearray()
        self._segments = deque()

    def __len__(self):
        return len(self._buffer)

    def append(self, chunk, stamp):
        if not chunk:
            return
        self._buffer.extend(chunk)
        if self._segments and self._segments[-1][1] == stamp:
            extent, _ = self._segments.pop()
            self._segments.append((extent + len(chunk), stamp))
        else:
            self._segments.append((len(chunk), stamp))

    def _stamp_at(self, offset):
        for extent, stamp in self._segments:
            if offset < extent:
                return stamp
            offset -= extent
        raise RuntimeError("Frame admission extent mismatch")

    def _consume(self, count):
        while count:
            extent, stamp = self._segments.popleft()
            if extent > count:
                self._segments.appendleft((extent - count, stamp))
                return
            count -= extent

    def take(self):
        before = len(self._buffer)
        start = self._buffer.find(self.MARKER)
        stamp = self._stamp_at(start) if start >= 0 else None
        frame = self._parser(self._buffer)
        self._consume(before - len(self._buffer))
        return None if frame is None else (frame, stamp)
