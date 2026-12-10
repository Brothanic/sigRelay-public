"""Independent CRC vector and synthetic assembled PG18 record fixtures."""
import struct
import unittest
from wal import crc32c, decode_record


def record(body):
    header = struct.pack('<IIQBBH', 24 + len(body), 42, 0, 0, 0, 0)
    return header + struct.pack('<I', crc32c(body + header)) + body


def image_record(info=3, length=1192, hole_offset=28):
    body = (struct.pack('<BBH', 0, 16, 0) + struct.pack('<HHB', length, hole_offset, info)
            + struct.pack('<IIII', 1663, 5, 123, 7) + bytes(length))
    return record(body)


class Wal(unittest.TestCase):
    def test_crc_vector(self):
        self.assertEqual(crc32c(b'123456789'), 0xe3069283)

    def test_decode_and_s1_metadata(self):
        image, = decode_record(image_record(), 'a', 100)
        self.assertEqual((image.relation, image.block, image.hole_length, image.apply),
                         ('base/5/123', 7, 7000, True))
        self.assertFalse(decode_record(image_record(info=1), 'a', 100)[0].apply)
        self.assertEqual(decode_record(image_record(info=2, length=8192, hole_offset=0), 'a', 100)[0].hole_length, 0)

    def test_corrupt_truncated_payload_and_same_rel(self):
        bad = bytearray(image_record())
        bad[-1] ^= 1
        for data in (bad, image_record()[:-1], record(b'\0\x80\0\0' + struct.pack('<I', 7)),
                     record(b'\xff\x02x')):
            with self.assertRaises(ValueError):
                decode_record(data, 'a', 100)

    def test_multiple_blocks_and_main_data(self):
        first = struct.pack('<BBHHHB', 0, 16, 0, 1192, 28, 3) + struct.pack('<IIII', 1663, 5, 123, 7)
        second = struct.pack('<BBHHHB', 1, 144, 0, 1192, 28, 3) + struct.pack('<I', 8)
        images = decode_record(record(first + second + b'\xff\x01' + bytes(2384) + b'x'), 'b', 101)
        self.assertEqual([i.block for i in images], [7, 8])
        self.assertTrue(all(i.twin == 'b' for i in images))
