// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/simd.cc, src/objects/simd.h

use core::sync::atomic::AtomicU8;
use core::sync::atomic::Ordering::Relaxed;
use crate::include::v8_internal::kHeapObjectTag;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::dcheck;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::string::SeqOneByteString;
use crate::src::objects::tagged::Tagged_Object;

// ArrayIndexOfIncludes only handles cases that can be efficiently
// vectorized:
//
//   * Searching for a Smi in a Smi array
//
//   * Searching for a Smi or Double in a Double array
//
//   * Searching for an object in an object array.
//
// Other cases should be dealt with either with the CSA builtin or with the
// inlined optimized code.
pub unsafe fn ArrayIndexOfIncludesSmiOrObject(
    array_start: usize,
    array_len: usize,
    from_index: usize,
    search_element: usize,
) -> usize {
    // The TurboFan-reduced Array.prototype.indexOf/includes path can pass
    // from_index >= array_len here. This also covers array_len == 0 case.
    if from_index >= array_len {
        return NOT_FOUND;
    }
    let array = (array_start - kHeapObjectTag as usize) as *const FixedArray;
    search(
        (&raw const (*array).flexible_array_member_data_).cast::<u32>(),
        array_len,
        from_index,
        search_element as u32,
    )
}

// |search_element| is no NaN, so it is equal to no hole.
pub unsafe fn ArrayIndexOfIncludesDouble(
    array_start: usize,
    array_len: usize,
    from_index: usize,
    search_element: usize,
) -> usize {
    if from_index >= array_len {
        return NOT_FOUND;
    }
    let element = if search_element & 1 == 0 {
        (search_element as i32 >> 1) as f64
    } else {
        HeapNumber::value((search_element - kHeapObjectTag as usize) as *const HeapNumber)
    };
    dcheck!(!element.is_nan(), c"!std::isnan(search_num)");
    let array = (array_start - kHeapObjectTag as usize) as *const FixedDoubleArray;
    search((&raw const (*array).flexible_array_member_data_).cast::<f64>(), array_len, from_index, element)
}

pub unsafe fn Uint8ArrayToHex(
    bytes: *const i8,
    length: usize,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    string_output: DirectHandle<SeqOneByteString>,
) -> Tagged_Object {
    let string = *rt::bit_cast::<DirectHandle<SeqOneByteString>, *const usize>(string_output);
    let bytes = bytes.cast::<u8>();
    let output = (&raw mut (*((string - kHeapObjectTag as usize) as *mut SeqOneByteString))
        .flexible_array_member_data_)
        .cast::<u8>();
    if is_shared.value_ {
        // Another thread may write there, so each byte is read once.
        let bytes = bytes.cast::<AtomicU8>();
        for i in 0..length {
            *output.cast::<u16>().add(i) = hex_of((*bytes.add(i)).load(Relaxed));
        }
    } else if length >= 16 {
        let mut i = 0;
        while length.wrapping_sub(i) >= 16 {
            write_hex(bytes.add(i), output.add(i).add(i));
            i = i.wrapping_add(16);
        }
        if i < length {
            // The last 16 bytes, some of them again.
            i = length.wrapping_sub(16);
            write_hex(bytes.add(i), output.add(i).add(i));
        }
    } else {
        for i in 0..length {
            *output.cast::<u16>().add(i) = hex_of(*bytes.add(i));
        }
    }
    rt::bit_cast(string)
}

/// Writes the bytes that the text names, up to the first pair with a character that is no digit. False if there is one.
pub unsafe fn ArrayBufferFromHex_const_u8(
    input_vector: *const base_Vector_d161b<u8>,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    buffer: *mut u8,
    output_length: usize,
) -> bool {
    dcheck!(output_length <= base_Vector_d161b::<u8>::size(*input_vector) / 2, c"output_length <= input_length / 2");
    let input = base_Vector_d161b::<u8>::begin(*input_vector);
    let mut i = 0;
    if !is_shared.value_ && output_length >= 16 {
        while output_length.wrapping_sub(i) >= 16 && read_hex(input.add(i).add(i), buffer.add(i)) {
            i = i.wrapping_add(16);
        }
        if i == output_length {
            return true;
        }
        // The last 16 bytes, some of them again.
        let last = output_length.wrapping_sub(16);
        if i > last && read_hex(input.add(last).add(last), buffer.add(last)) {
            return true;
        }
    }
    while i < output_length {
        let pair = input.add(i).add(i);
        let (first, second) = (worth(pair), worth(pair.add(1)));
        if first | second > 15 {
            return false;
        }
        (*buffer.add(i).cast::<AtomicU8>()).store((first << 4 | second) as u8, Relaxed);
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn ArrayBufferFromHex_const_u16(
    input_vector: *const base_Vector_d161b<u16>,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    buffer: *mut u8,
    output_length: usize,
) -> bool {
    dcheck!(output_length <= base_Vector_d161b::<u16>::size(*input_vector) / 2, c"output_length <= input_length / 2");
    let input = base_Vector_d161b::<u16>::begin(*input_vector);
    let mut i = 0;
    if !is_shared.value_ && output_length >= 16 {
        while output_length.wrapping_sub(i) >= 16 && read_hex(input.add(i).add(i), buffer.add(i)) {
            i = i.wrapping_add(16);
        }
        if i == output_length {
            return true;
        }
        // The last 16 bytes, some of them again.
        let last = output_length.wrapping_sub(16);
        if i > last && read_hex(input.add(last).add(last), buffer.add(last)) {
            return true;
        }
    }
    while i < output_length {
        let pair = input.add(i).add(i);
        let (first, second) = (worth(pair), worth(pair.add(1)));
        if first | second > 15 {
            return false;
        }
        (*buffer.add(i).cast::<AtomicU8>()).store((first << 4 | second) as u8, Relaxed);
        i = i.wrapping_add(1);
    }
    true
}

/// All callers ask only whether the index is negative.
const NOT_FOUND: usize = usize::MAX;

const _CMP_EQ_OQ: i32 = 0;

/// What `search` compares, as many as 32 bytes hold.
trait Element: Copy + PartialEq {
    fn everywhere(self) -> rt::x86::__m256i;
    /// All ones where an element is equal to that of `wanted`.
    unsafe fn equal(array: *const Self, wanted: rt::x86::__m256i) -> rt::x86::__m256i;
}

impl Element for u32 {
    #[inline(always)]
    fn everywhere(self) -> rt::x86::__m256i { unsafe { rt::x86::_mm256_set1_epi32(self as i32) } }

    #[inline(always)]
    unsafe fn equal(array: *const u32, wanted: rt::x86::__m256i) -> rt::x86::__m256i {
        rt::x86::_mm256_cmpeq_epi32(rt::x86::_mm256_loadu_si256(array.cast()), wanted)
    }
}

impl Element for f64 {
    #[inline(always)]
    fn everywhere(self) -> rt::x86::__m256i { unsafe { rt::x86::_mm256_castpd_si256(rt::x86::_mm256_set1_pd(self)) } }

    #[inline(always)]
    unsafe fn equal(array: *const f64, wanted: rt::x86::__m256i) -> rt::x86::__m256i {
        rt::x86::_mm256_castpd_si256(rt::x86::_mm256_cmp_pd::<_CMP_EQ_OQ>(
            rt::x86::_mm256_loadu_pd(array),
            rt::x86::_mm256_castsi256_pd(wanted),
        ))
    }
}

/// The index of the first `element` from `index` on. The array may be at any address.
#[inline(always)]
unsafe fn search<T: Element>(array: *const T, array_len: usize, index: usize, element: T) -> usize {
    let count = 32 / size_of::<T>();
    let wanted = element.everywhere();
    let mut at = index;
    // 128 bytes at once, until it is in there.
    while array_len.wrapping_sub(at) >= 4 * count {
        let place = array.add(at);
        let first = rt::x86::_mm256_or_si256(T::equal(place, wanted), T::equal(place.add(count), wanted));
        let second =
            rt::x86::_mm256_or_si256(T::equal(place.add(2 * count), wanted), T::equal(place.add(3 * count), wanted));
        if rt::x86::_mm256_movemask_epi8(rt::x86::_mm256_or_si256(first, second)) != 0 {
            break;
        }
        at = at.wrapping_add(4 * count);
    }
    while array_len.wrapping_sub(at) >= count {
        let equal = rt::x86::_mm256_movemask_epi8(T::equal(array.add(at), wanted));
        if equal != 0 {
            return at.wrapping_add(equal.trailing_zeros() as usize / size_of::<T>());
        }
        at = at.wrapping_add(count);
    }
    while at < array_len {
        if *array.add(at) == element {
            return at;
        }
        at = at.wrapping_add(1);
    }
    NOT_FOUND
}

/// The two digits of a byte, the first one in the low half.
#[inline(always)]
fn hex_of(byte: u8) -> u16 {
    let nibbles = (byte as u32 & 15) << 8 | byte as u32 >> 4;
    // 1 in each half that is above 9.
    let letters = (nibbles + 0x7676) >> 7 & 0x0101;
    (nibbles + 0x3030 + letters * (b'a' - b'0' - 10) as u32) as u16
}

/// Writes 32 digits for 16 bytes.
#[inline(always)]
unsafe fn write_hex(bytes: *const u8, output: *mut u8) {
    let digits = rt::x86::_mm256_broadcastsi128_si256(rt::x86::_mm_loadu_si128(b"0123456789abcdef".as_ptr().cast()));
    let words = rt::x86::_mm256_cvtepu8_epi16(rt::x86::_mm_loadu_si128(bytes.cast()));
    let nibbles = rt::x86::_mm256_and_si256(
        rt::x86::_mm256_or_si256(rt::x86::_mm256_slli_epi16(words, 8), rt::x86::_mm256_srli_epi16(words, 4)),
        rt::x86::_mm256_set1_epi8(15),
    );
    rt::x86::_mm256_storeu_si256(output.cast(), rt::x86::_mm256_shuffle_epi8(digits, nibbles));
}

/// A character of a string.
trait Character: Copy {
    /// 32 of them as bytes. What doesn't fit becomes one that is no digit.
    unsafe fn load(at: *const Self) -> rt::x86::__m256i;
    fn code(self) -> u32;
}

impl Character for u8 {
    #[inline(always)]
    unsafe fn load(at: *const u8) -> rt::x86::__m256i { rt::x86::_mm256_loadu_si256(at.cast()) }

    #[inline(always)]
    fn code(self) -> u32 { self as u32 }
}

impl Character for u16 {
    #[inline(always)]
    unsafe fn load(at: *const u16) -> rt::x86::__m256i {
        let most = rt::x86::_mm256_set1_epi16(255);
        let first = rt::x86::_mm256_min_epu16(rt::x86::_mm256_loadu_si256(at.cast()), most);
        let second = rt::x86::_mm256_min_epu16(rt::x86::_mm256_loadu_si256(at.add(16).cast()), most);
        rt::x86::_mm256_set_m128i(low_bytes(second), low_bytes(first))
    }

    #[inline(always)]
    fn code(self) -> u32 { self as u32 }
}

/// The low byte of each 16 bits.
#[inline(always)]
unsafe fn low_bytes(words: rt::x86::__m256i) -> rt::x86::__m128i {
    rt::bit_cast(rt::vector::convert::<u8, u16, 16>(rt::bit_cast(words)))
}

/// What a character is worth as a digit, or 255.
static WORTHS: [u8; 256] = {
    let mut all = [255; 256];
    let mut i = 0;
    while i < 10 {
        all[b'0' as usize + i] = i as u8;
        i += 1;
    }
    while i < 16 {
        all[b'a' as usize + i - 10] = i as u8;
        all[b'A' as usize + i - 10] = i as u8;
        i += 1;
    }
    all
};

#[inline(always)]
unsafe fn worth<T: Character>(at: *const T) -> u32 {
    let code = (*at).code();
    if code < 256 { *WORTHS.as_ptr().add(code as usize) as u32 } else { 255 }
}

/// Writes the 16 bytes that 32 characters name, or nothing if one of these is no digit.
#[inline(always)]
unsafe fn read_hex<T: Character>(input: *const T, output: *mut u8) -> bool {
    let codes = T::load(input);
    // '0' to '9' come to 0xf6 to 0xff, and the next number brings all others below them.
    let digits = rt::x86::_mm256_subs_epu8(
        rt::x86::_mm256_sub_epi8(codes, rt::x86::_mm256_set1_epi8(b'9' as i8 + 1)),
        rt::x86::_mm256_set1_epi8(6),
    );
    let digits = rt::x86::_mm256_sub_epi8(digits, rt::x86::_mm256_set1_epi8(0xf0u8 as i8));
    let letters = rt::x86::_mm256_sub_epi8(
        rt::x86::_mm256_or_si256(codes, rt::x86::_mm256_set1_epi8(32)),
        rt::x86::_mm256_set1_epi8(b'a' as i8),
    );
    // What is no digit is above 15 in both.
    let worths = rt::x86::_mm256_min_epu8(digits, rt::x86::_mm256_adds_epu8(letters, rt::x86::_mm256_set1_epi8(10)));
    if rt::x86::_mm256_movemask_epi8(rt::x86::_mm256_adds_epu8(worths, rt::x86::_mm256_set1_epi8(0x70))) != 0 {
        return false;
    }
    // The first digit of a pair is in the low half.
    let bytes = rt::x86::_mm256_or_si256(rt::x86::_mm256_slli_epi16(worths, 4), rt::x86::_mm256_srli_epi16(worths, 8));
    rt::x86::_mm_storeu_si128(output.cast(), low_bytes(bytes));
    true
}
