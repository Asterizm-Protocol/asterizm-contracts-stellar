// Self-contained: decodes Stellar StrKey (C.../G...) and EVM 0x... to 0x{64hex}

// ---- utils: base32 (RFC4648, no padding) ----
const B32_ALPH = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const B32_MAP = (() => {
    const m = new Map();
    for (let i = 0; i < B32_ALPH.length; i++) m.set(B32_ALPH[i], i);
    return m;
})();

function normalizeB32(s) {
    return s.toUpperCase().replaceAll("0", "O").replaceAll("1", "I"); // частые опечатки
}

function base32DecodeRFC4648(str) {
    const s = normalizeB32(str).replace(/=+$/g, "");
    let bits = 0, value = 0;
    const out = [];
    for (const ch of s) {
        const v = B32_MAP.get(ch);
        if (v === undefined) throw new Error("Invalid base32 char: " + ch);
        value = (value << 5) | v;
        bits += 5;
        if (bits >= 8) {
            out.push((value >>> (bits - 8)) & 0xff);
            bits -= 8;
        }
    }
    return Buffer.from(out);
}

// ---- utils: CRC16-XModem (little-endian in StrKey) ----
function crc16Xmodem(buf) {
    let crc = 0x0000;
    for (const byte of buf) {
        crc ^= (byte & 0xff) << 8;
        for (let i = 0; i < 8; i++) {
            crc = (crc & 0x8000) ? ((crc << 1) ^ 0x1021) : (crc << 1);
            crc &= 0xffff;
        }
    }
    return crc;
}

// ---- Stellar C... / G... -> bytes32 (Buffer) ----
function stellarStrKeyToBytes32(strkey) {
    const s = normalizeB32(strkey.trim());
    if (!/^[CG]/.test(s)) throw new Error("Not a Stellar C.../G... address");

    // Полная строка StrKey целиком base32-кодирована — ничего не отрезаем
    const decoded = base32DecodeRFC4648(s);
    if (decoded.length < 3) throw new Error("StrKey too short");

    const data = decoded.slice(0, -2);
    const givenCrc = decoded.readUInt16LE(decoded.length - 2);
    const calcCrc = crc16Xmodem(data);
    if (givenCrc !== calcCrc) throw new Error("Bad StrKey checksum");

    const version = data[0];           // можем проверить при желании
    const payload = data.slice(1);     // должно быть 32 байта
    if (payload.length !== 32) throw new Error("StrKey payload is not 32 bytes");
    return payload;
}

// ---- EVM 0x... -> bytes32 (Buffer) ----
function evmToBytes32(evm) {
    const clean = evm.replace(/^0x/i, "");
    if (!/^[0-9a-fA-F]{40}$/.test(clean)) throw new Error("Invalid EVM address");
    return Buffer.from(clean.padStart(64, "0").toLowerCase(), "hex");
}

// ---- main: universal ----
function toBytes32(address) {
    if (/^0x/i.test(address)) return "0x" + evmToBytes32(address).toString("hex");
    if (/^[CG]/i.test(address)) return "0x" + stellarStrKeyToBytes32(address).toString("hex");
    throw new Error("Unsupported address format");
}

// ---- examples (замени на свои) ----
try {
    console.log({
        "Example C -> bytes32:": toBytes32("CCKXXYPESUAETPYWKKWBOWKQQ6O7RCU7MMZJ5OKDIUHIXNQENCB3Z6GK"),
        "Example G -> bytes32:": toBytes32("GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J"),
        "Example EVM -> bytes32:": toBytes32("0x9d49d6128bBB79131a58707BA70fa631Bd5aEC25"),
    });

    const [address] = process.argv.slice(2);
    if (address) {
        console.log({ "Address result:": toBytes32(address) });
    }
} catch (e) {
    console.error(e.message);
}
