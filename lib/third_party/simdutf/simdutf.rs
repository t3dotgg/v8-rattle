// From third_party/simdutf/simdutf.h

pub type error_code = u32;
pub const SUCCESS: error_code = 0;
pub const HEADER_BITS: error_code = 1;
pub const TOO_SHORT: error_code = 2;
pub const TOO_LONG: error_code = 3;
pub const OVERLONG: error_code = 4;
pub const TOO_LARGE: error_code = 5;
pub const SURROGATE: error_code = 6;
pub const INVALID_BASE64_CHARACTER: error_code = 7;
pub const BASE64_INPUT_REMAINDER: error_code = 8;
pub const BASE64_EXTRA_BITS: error_code = 9;
pub const OUTPUT_BUFFER_TOO_SMALL: error_code = 10;
pub const OTHER: error_code = 11;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct result {
    pub error: error_code,
    pub count: usize,
}

impl result {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { error: SUCCESS, count: 0 } }
}

// base64_options are used to specify the base64 encoding options.
// ASCII spaces are ' ', '\t', '\n', '\r', '\f'
// garbage characters are characters that are not part of the base64 alphabet
// nor ASCII spaces.
pub const base64_reverse_padding: usize = 2;

pub type base64_options = usize;
pub const base64_default: base64_options = 0;
pub const base64_url: base64_options = 1;
pub const base64_default_no_padding: base64_options = base64_default | base64_reverse_padding;
pub const base64_url_with_padding: base64_options = base64_url | base64_reverse_padding;
pub const base64_default_accept_garbage: base64_options = 4;
pub const base64_url_accept_garbage: base64_options = 5;
pub const base64_default_or_url: base64_options = 8;
pub const base64_default_or_url_accept_garbage: base64_options = 12;

// last_chunk_handling_options are used to specify the handling of the last
// chunk in base64 decoding.
// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-frombase64
pub type last_chunk_handling_options = usize;
pub const loose: last_chunk_handling_options = 0;
pub const strict: last_chunk_handling_options = 1;
pub const stop_before_partial: last_chunk_handling_options = 2;
pub const only_full_chunks: last_chunk_handling_options = 3;
