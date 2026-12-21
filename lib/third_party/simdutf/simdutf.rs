// From third_party/simdutf/simdutf.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// end file include/simdutf/encoding_types.h */
// begin file include/simdutf/error.h

pub type error_code = u32;
pub const SUCCESS: error_code = 0;
/// Any byte must have fewer than 5 header bits.
pub const HEADER_BITS: error_code = 1;
/// The leading byte must be followed by N-1 continuation bytes,
/// where N is the UTF-8 character length This is also the error
/// when the input is truncated.
pub const TOO_SHORT: error_code = 2;
/// We either have too many consecutive continuation bytes or the
/// string starts with a continuation byte.
pub const TOO_LONG: error_code = 3;
/// The decoded character must be above U+7F for two-byte characters,
/// U+7FF for three-byte characters, and U+FFFF for four-byte
/// characters.
pub const OVERLONG: error_code = 4;
/// The decoded character must be less than or equal to
/// U+10FFFF,less than or equal than U+7F for ASCII OR less than
/// equal than U+FF for Latin1
pub const TOO_LARGE: error_code = 5;
/// The decoded character must be not be in U+D800...DFFF (UTF-8 or
/// UTF-32)
/// OR
/// a high surrogate must be followed by a low surrogate
/// and a low surrogate must be preceded by a high surrogate
/// (UTF-16)
/// OR
/// there must be no surrogate at all and one is
/// found (Latin1 functions)
/// OR
/// *specifically* for the function
/// utf8_length_from_utf16_with_replacement, a surrogate (whether
/// in error or not) has been found (I.e., whether we are in the
/// Basic Multilingual Plane or not).
pub const SURROGATE: error_code = 6;
/// Found a character that cannot be part of a valid
/// base64 string. This may include a misplaced
/// padding character ('=').
pub const INVALID_BASE64_CHARACTER: error_code = 7;
/// The base64 input terminates with a single
/// character, excluding padding (=). It is also used
/// in strict mode when padding is not adequate.
pub const BASE64_INPUT_REMAINDER: error_code = 8;
/// The base64 input terminates with non-zero
/// padding bits.
pub const BASE64_EXTRA_BITS: error_code = 9;
/// The provided buffer is too small.
pub const OUTPUT_BUFFER_TOO_SMALL: error_code = 10;
/// Not related to validation/transcoding.
pub const OTHER: error_code = 11;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result {
    pub error: error_code,
    /// In case of error, indicates the position of the error. In
    /// case of success, indicates the number of code units
    /// validated/written.
    pub count: usize,
}

impl result {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { error: SUCCESS, count: 0 } }
}

/// base64_options are used to specify the base64 encoding options.
/// ASCII spaces are ' ', '\t', '\n', '\r', '\f'
/// garbage characters are characters that are not part of the base64 alphabet
/// nor ASCII spaces.
/// modifier for base64_default and base64_url
pub const BASE64_REVERSE_PADDING: usize = 2;

pub type base64_options = usize;
/// standard base64 format (with padding)
pub const BASE64_DEFAULT: base64_options = 0;
/// base64url format (no padding)
pub const BASE64_URL: base64_options = 1;
/// standard base64 format without padding
pub const BASE64_DEFAULT_NO_PADDING: base64_options = BASE64_DEFAULT | BASE64_REVERSE_PADDING;
/// base64url with padding
pub const BASE64_URL_WITH_PADDING: base64_options = BASE64_URL | BASE64_REVERSE_PADDING;
/// standard base64 format accepting garbage characters, the input stops
/// with the first '=' if any
pub const BASE64_DEFAULT_ACCEPT_GARBAGE: base64_options = 4;
/// base64url format accepting garbage characters, the input stops with
/// the first '=' if any
pub const BASE64_URL_ACCEPT_GARBAGE: base64_options = 5;
/// standard/base64url hybrid format (only meaningful for decoding!)
pub const BASE64_DEFAULT_OR_URL: base64_options = 8;
/// standard/base64url hybrid format accepting garbage characters
/// (only meaningful for decoding!), the input stops with the first '='
/// if any
pub const BASE64_DEFAULT_OR_URL_ACCEPT_GARBAGE: base64_options = 12;

/// last_chunk_handling_options are used to specify the handling of the last
/// chunk in base64 decoding.
/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-frombase64
pub type last_chunk_handling_options = usize;
/// standard base64 format, decode partial final chunk
pub const LOOSE: last_chunk_handling_options = 0;
/// error when the last chunk is partial, 2 or 3 chars, and
/// unpadded, or non-zero bit padding
pub const STRICT: last_chunk_handling_options = 1;
/// if the last chunk is partial, ignore it (no error)
pub const STOP_BEFORE_PARTIAL: last_chunk_handling_options = 2;
/// only decode full blocks (4 base64 characters, no padding)
pub const ONLY_FULL_CHUNKS: last_chunk_handling_options = 3;
