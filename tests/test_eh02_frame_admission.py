"""Developmental regression cases for local read/dispatch authority."""
import unittest
from asterion_remote.frame_admission import FrameAdmission, TimedMJPEGBuffer
from asterion_remote.live_stream import _take_mjpeg_frame


def wire(payload=b'one'):
    jpeg=b'\xff\xd8'+payload+b'\xff\xd9'
    return (b'--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: '+
            str(len(jpeg)).encode()+b'\r\n\r\n'+jpeg+b'\r\n')


class FrameAdmissionTest(unittest.TestCase):
    def setUp(self):
        self.now=1.0
        self.gate=FrameAdmission(lambda:self.now)
        self.buffer=TimedMJPEGBuffer(_take_mjpeg_frame)

    def test_partial_before_input_cannot_mint_ticket_after_ack(self):
        frame=wire()
        original=self.gate.capture()
        self.buffer.append(frame[:20],original)
        self.assertIsNone(self.buffer.take())
        ticket=self.gate.begin_input()
        self.assertFalse(self.gate.current(original))
        self.assertIsNone(self.gate.capture())
        self.gate.end_input(ticket)
        self.now=2
        self.buffer.append(frame[20:],self.gate.capture())
        _,stamp=self.buffer.take()
        self.assertEqual(stamp,original)
        self.assertFalse(self.gate.current(stamp))

    def test_tail_and_new_prefix_have_distinct_admissions(self):
        one,two=wire(),wire(b'two')
        old=self.gate.capture()
        self.buffer.append(one[:-4],old)
        self.assertIsNone(self.buffer.take())
        self.now=2
        new=self.gate.capture()
        self.buffer.append(one[-4:]+two[:23],new)
        self.assertEqual(self.buffer.take()[1],old)
        self.assertIsNone(self.buffer.take())
        self.now=3
        self.buffer.append(two[23:],self.gate.capture())
        self.assertEqual(self.buffer.take()[1],new)
        self.assertEqual(len(self.buffer),0)

    def test_reads_during_input_and_stale_finalizer(self):
        ticket=self.gate.begin_input()
        self.buffer.append(wire()[:17],self.gate.capture())
        self.assertIsNone(self.buffer.take())
        self.gate.end_input(ticket)
        second=self.gate.begin_input()
        self.assertFalse(self.gate.end_input(ticket))
        self.assertTrue(self.gate.input_current(second))
        self.gate.end_input(second)
        self.buffer.append(wire()[17:],self.gate.capture())
        self.assertIsNone(self.buffer.take()[1])

    def test_split_marker_after_junk_keeps_original_prefix(self):
        data=wire()
        self.buffer.append(b'x'*100+data[:7],self.gate.capture())
        self.assertIsNone(self.buffer.take())
        self.now=4
        self.buffer.append(data[7:],self.gate.capture())
        self.assertEqual(self.buffer.take()[1],(0,1.0))


if __name__=='__main__':
    unittest.main()
