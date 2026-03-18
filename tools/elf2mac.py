#!/usr/bin/env python3
"""
elf2mac.py - Convert a flat m68k binary into a MacBinary file with CODE resources.

Usage: elf2mac.py <input.bin> <output.bin> [app_name]

Takes a flat binary (from objcopy -O binary) and wraps it in CODE 0 (jump table)
and CODE 1 (code) resources, output as MacBinary format.
"""

import struct
import sys
import time

# --- Big-endian helpers ---

def byte(b):
    return struct.pack('>B', b)

def word(w):
    return struct.pack('>H', w)

def long(l):
    return struct.pack('>I', l)

def ostype(s):
    return s.encode('ascii')[:4].ljust(4, b'?')


# --- CODE 0: Jump table (from Retro68's SingleSegmentApp) ---
#
#   00 00 00 28  above A5 size (40 bytes for QuickDraw globals)
#   00 00 00 00  below A5 size
#   00 00 00 08  jump table size (8 bytes = 1 entry)
#   00 00 00 20  offset from A5 to jump table (32)
#   00 00        offset within CODE 1 (entry at start)
#   3F 3C 00 01  MOVE.W #1, -(SP)   ; push segment number
#   A9 F0        _LoadSeg trap       ; load CODE 1

CODE_0 = bytes.fromhex(
    '00000028 00000000 00000008 00000020'
    '0000 3F3C 0001 A9F0'
    .replace(' ', '')
)


def build_code_1(flat_binary):
    """Build CODE 1 resource: 4-byte header + flat code."""
    return (
        word(0) +       # offset to first jump table entry for this segment
        word(1) +       # number of jump table entries
        flat_binary
    )


def build_resource_fork(resources):
    """
    Build a Mac resource fork from a list of (type, id, data, attrs) tuples.
    Returns the complete resource fork as bytes.
    """
    # --- Resource data section ---
    res_data = bytearray()
    offsets = {}
    for rtype, rid, rdata, rattrs in resources:
        offset = len(res_data)
        offset_with_attrs = (rattrs << 24) | (offset & 0xFFFFFF)
        offsets[(rtype, rid)] = offset_with_attrs
        res_data += long(len(rdata))
        res_data += rdata

    # --- Resource map ---
    res_map = bytearray()

    # Map header: 16 reserved + 4 handle + 2 refnum + 2 attrs = 24 bytes
    res_map += b'\x00' * 24

    # Offset from map start to type list (at byte 28)
    type_list_offset = 28
    res_map += word(type_list_offset)  # offset to type list

    # Placeholder for name list offset
    name_list_off_pos = len(res_map)
    res_map += word(0)

    # --- Type list ---
    by_type = {}
    for rtype, rid, rdata, rattrs in resources:
        by_type.setdefault(rtype, []).append(rid)

    type_list_start = len(res_map)
    res_map += word(len(by_type) - 1)  # number of types - 1

    type_entry_positions = {}
    for rtype in by_type:
        type_entry_positions[rtype] = len(res_map)
        res_map += ostype(rtype)
        res_map += word(len(by_type[rtype]) - 1)
        res_map += word(0)  # placeholder for ref list offset

    # --- Reference lists ---
    for rtype in by_type:
        ref_list_offset = len(res_map) - type_list_start
        pos = type_entry_positions[rtype] + 6
        struct.pack_into('>H', res_map, pos, ref_list_offset)

        for rid in by_type[rtype]:
            res_map += word(rid & 0xFFFF)
            res_map += word(0xFFFF)              # no name
            res_map += long(offsets[(rtype, rid)])
            res_map += long(0)                   # reserved

    # --- Name list (empty) ---
    name_list_pos = len(res_map)
    struct.pack_into('>H', res_map, name_list_off_pos, name_list_pos)

    # --- Assemble fork ---
    header = bytearray(256)
    data_offset = 256
    map_offset = data_offset + len(res_data)

    struct.pack_into('>I', header, 0, data_offset)
    struct.pack_into('>I', header, 4, map_offset)
    struct.pack_into('>I', header, 8, len(res_data))
    struct.pack_into('>I', header, 12, len(res_map))

    return bytes(header) + bytes(res_data) + bytes(res_map)


def crc16(data):
    """MacBinary CRC-16/XMODEM."""
    CRC16_TABLE = [
        0x0000, 0x1021, 0x2042, 0x3063, 0x4084, 0x50A5, 0x60C6, 0x70E7,
        0x8108, 0x9129, 0xA14A, 0xB16B, 0xC18C, 0xD1AD, 0xE1CE, 0xF1EF,
        0x1231, 0x0210, 0x3273, 0x2252, 0x52B5, 0x4294, 0x72F7, 0x62D6,
        0x9339, 0x8318, 0xB37B, 0xA35A, 0xD3BD, 0xC39C, 0xF3FF, 0xE3DE,
        0x2462, 0x3443, 0x0420, 0x1401, 0x64E6, 0x74C7, 0x44A4, 0x5485,
        0xA56A, 0xB54B, 0x8528, 0x9509, 0xE5EE, 0xF5CF, 0xC5AC, 0xD58D,
        0x3653, 0x2672, 0x1611, 0x0630, 0x76D7, 0x66F6, 0x5695, 0x46B4,
        0xB75B, 0xA77A, 0x9719, 0x8738, 0xF7DF, 0xE7FE, 0xD79D, 0xC7BC,
        0x48C4, 0x58E5, 0x6886, 0x78A7, 0x0840, 0x1861, 0x2802, 0x3823,
        0xC9CC, 0xD9ED, 0xE98E, 0xF9AF, 0x8948, 0x9969, 0xA90A, 0xB92B,
        0x5AF5, 0x4AD4, 0x7AB7, 0x6A96, 0x1A71, 0x0A50, 0x3A33, 0x2A12,
        0xDBFD, 0xCBDC, 0xFBBF, 0xEB9E, 0x9B79, 0x8B58, 0xBB3B, 0xAB1A,
        0x6CA6, 0x7C87, 0x4CE4, 0x5CC5, 0x2C22, 0x3C03, 0x0C60, 0x1C41,
        0xEDAE, 0xFD8F, 0xCDEC, 0xDDCD, 0xAD2A, 0xBD0B, 0x8D68, 0x9D49,
        0x7E97, 0x6EB6, 0x5ED5, 0x4EF4, 0x3E13, 0x2E32, 0x1E51, 0x0E70,
        0xFF9F, 0xEFBE, 0xDFDD, 0xCFFC, 0xBF1B, 0xAF3A, 0x9F59, 0x8F78,
        0x9188, 0x81A9, 0xB1CA, 0xA1EB, 0xD10C, 0xC12D, 0xF14E, 0xE16F,
        0x1080, 0x00A1, 0x30C2, 0x20E3, 0x5004, 0x4025, 0x7046, 0x6067,
        0x83B9, 0x9398, 0xA3FB, 0xB3DA, 0xC33D, 0xD31C, 0xE37F, 0xF35E,
        0x02B1, 0x1290, 0x22F3, 0x32D2, 0x4235, 0x5214, 0x6277, 0x7256,
        0xB5EA, 0xA5CB, 0x95A8, 0x8589, 0xF56E, 0xE54F, 0xD52C, 0xC50D,
        0x34E2, 0x24C3, 0x14A0, 0x0481, 0x7466, 0x6447, 0x5424, 0x4405,
        0xA7DB, 0xB7FA, 0x8799, 0x97B8, 0xE75F, 0xF77E, 0xC71D, 0xD73C,
        0x26D3, 0x36F2, 0x0691, 0x16B0, 0x6657, 0x7676, 0x4615, 0x5634,
        0xD94C, 0xC96D, 0xF90E, 0xE92F, 0x99C8, 0x89E9, 0xB98A, 0xA9AB,
        0x5844, 0x4865, 0x7806, 0x6827, 0x18C0, 0x08E1, 0x3882, 0x28A3,
        0xCB7D, 0xDB5C, 0xEB3F, 0xFB1E, 0x8BF9, 0x9BD8, 0xABBB, 0xBB9A,
        0x4A75, 0x5A54, 0x6A37, 0x7A16, 0x0AF1, 0x1AD0, 0x2AB3, 0x3A92,
        0xFD2E, 0xED0F, 0xDD6C, 0xCD4D, 0xBDAA, 0xAD8B, 0x9DE8, 0x8DC9,
        0x7C26, 0x6C07, 0x5C64, 0x4C45, 0x3CA2, 0x2C83, 0x1CE0, 0x0CC1,
        0xEF1F, 0xFF3E, 0xCF5D, 0xDF7C, 0xAF9B, 0xBFBA, 0x8FD9, 0x9FF8,
        0x6E17, 0x7E36, 0x4E55, 0x5E74, 0x2E93, 0x3EB2, 0x0ED1, 0x1EF0,
    ]
    crc = 0
    for b in data:
        crc = ((crc << 8) ^ CRC16_TABLE[((b) ^ (crc >> 8)) & 0xFF]) & 0xFFFF
    return crc


def build_macbinary(filename, file_type, creator, rsrc_fork, data_fork=b''):
    """Build a MacBinary II file."""
    fname = filename.encode('ascii')[:63]

    mac_epoch = -2082844800
    mac_time = int(time.time()) - mac_epoch

    hdr = bytearray(128)
    hdr[0] = 0
    hdr[1] = len(fname)
    hdr[2:2+len(fname)] = fname
    hdr[65:69] = ostype(file_type)
    hdr[69:73] = ostype(creator)
    struct.pack_into('>I', hdr, 83, len(data_fork))
    struct.pack_into('>I', hdr, 87, len(rsrc_fork))
    struct.pack_into('>I', hdr, 91, mac_time)
    struct.pack_into('>I', hdr, 95, mac_time)

    crc = crc16(hdr[:124])
    struct.pack_into('>H', hdr, 124, crc)

    out = bytes(hdr)
    out += data_fork
    if len(data_fork) % 128:
        out += b'\x00' * (128 - len(data_fork) % 128)
    out += rsrc_fork
    if len(rsrc_fork) % 128:
        out += b'\x00' * (128 - len(rsrc_fork) % 128)

    return out


def main():
    if len(sys.argv) < 3:
        print(f"Usage: {sys.argv[0]} <input.bin> <output.bin> [app_name]")
        sys.exit(1)

    input_path = sys.argv[1]
    output_path = sys.argv[2]
    app_name = sys.argv[3] if len(sys.argv) > 3 else 'MacSeRust'

    with open(input_path, 'rb') as f:
        flat_binary = f.read()

    print(f"Code size: {len(flat_binary)} bytes")

    code_0 = CODE_0
    code_1 = build_code_1(flat_binary)

    # Only CODE resources — ALRT/DITL come from Rez
    resources = [
        ('CODE', 0, code_0, 0),
        ('CODE', 1, code_1, 0),
    ]
    rsrc_fork = build_resource_fork(resources)

    macbin = build_macbinary(app_name, 'APPL', '????', rsrc_fork)

    with open(output_path, 'wb') as f:
        f.write(macbin)

    print(f"Wrote {len(macbin)} bytes to {output_path}")
    print(f"  CODE 0: {len(code_0)} bytes (jump table)")
    print(f"  CODE 1: {len(code_1)} bytes (code)")
    print(f"  Resource fork: {len(rsrc_fork)} bytes")


if __name__ == '__main__':
    main()
