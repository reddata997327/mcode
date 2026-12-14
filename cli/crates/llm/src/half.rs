//! `f16`: the half-precision type the quant blocks store, with the one conversion the format needs.
//!
//! This is a 30-line stand-in for the `half` crate: the GGUF/Q-block layouts keep deltas as
//! IEEE-754 binary16, so all a reader needs is `to_f32`, `from_f32` and the raw bits.

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct f16(u16);

impl f16 {
    pub const fn from_bits(bits: u16) -> f16 {
        f16(bits)
    }

    pub const fn to_bits(self) -> u16 {
        self.0
    }

    pub const fn to_le_bytes(self) -> [u8; 2] {
        self.0.to_le_bytes()
    }

    pub const fn from_le_bytes(bytes: [u8; 2]) -> f16 {
        f16(u16::from_le_bytes(bytes))
    }

    /// IEEE-754 binary16 -> binary32 (exact, including subnormals, inf and NaN).
    pub fn to_f32(self) -> f32 {
        let bits = self.0 as u32;
        let sign = (bits & 0x8000) << 16;
        let exponent = (bits >> 10) & 0x1f;
        let mantissa = bits & 0x3ff;
        let out = match exponent {
            0 => {
                if mantissa == 0 {
                    sign
                } else {
                    // subnormal: renormalise, 2^-24 * mantissa
                    let mut mantissa = mantissa;
                    let mut exponent = 127 - 15 + 1;
                    while mantissa & 0x400 == 0 {
                        mantissa <<= 1;
                        exponent -= 1;
                    }
                    mantissa &= 0x3ff;
                    sign | ((exponent as u32) << 23) | (mantissa << 13)
                }
            }
            0x1f => sign | 0x7f80_0000 | (mantissa << 13),
            _ => sign | ((exponent + 127 - 15) << 23) | (mantissa << 13),
        };
        f32::from_bits(out)
    }

    /// binary32 -> binary16, round to nearest even.
    pub fn from_f32(value: f32) -> f16 {
        let bits = value.to_bits();
        let sign = ((bits >> 16) & 0x8000) as u16;
        let exponent = ((bits >> 23) & 0xff) as i32;
        let mantissa = bits & 0x7f_ffff;
        if exponent == 0xff {
            // inf / NaN
            let payload = if mantissa == 0 { 0 } else { 0x200 | ((mantissa >> 13) as u16 & 0x3ff) };
            return f16(sign | 0x7c00 | payload);
        }
        let unbiased = exponent - 127 + 15;
        if unbiased >= 0x1f {
            return f16(sign | 0x7c00); // overflow -> inf
        }
        if unbiased <= 0 {
            if unbiased < -10 {
                return f16(sign); // underflow -> zero
            }
            let mantissa = mantissa | 0x80_0000;
            let shift = (14 - unbiased) as u32;
            let half = mantissa >> shift;
            let round = (mantissa >> (shift - 1)) & 1;
            let sticky = (mantissa & ((1 << (shift - 1)) - 1)) != 0;
            let mut out = half as u16 + u16::from(round == 1 && (sticky || half & 1 == 1));
            if out & 0x400 != 0 {
                return f16(sign | 0x0400);
            }
            out |= sign;
            return f16(out);
        }
        let mut out = sign | ((unbiased as u16) << 10) | ((mantissa >> 13) as u16);
        let round = (mantissa >> 12) & 1;
        let sticky = (mantissa & 0xfff) != 0;
        if round == 1 && (sticky || out & 1 == 1) {
            out = out.wrapping_add(1);
        }
        f16(out)
    }
}

impl From<f32> for f16 {
    fn from(value: f32) -> f16 {
        f16::from_f32(value)
    }
}

impl From<f16> for f32 {
    fn from(value: f16) -> f32 {
        value.to_f32()
    }
}
