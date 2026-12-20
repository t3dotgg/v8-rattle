// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/utils-inl.h, src/utils/utils.cc, src/utils/utils.h

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{feof, ferror, fflush, fseek, ftell, fwrite, rewind, stdin, stdout};
use crate::include::v8_platform::Platform_vtable;
use crate::lib::__algorithm::mismatch::mismatch_5ce0;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::ast::ast_value_factory::OneByteStringStream;
use crate::src::base::hashing::{hash, hash32, hash64};
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::memory::base_ReadUnalignedValue_u8_ptr_48_e18b9;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeConstants;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::common::globals::{IeeeDoubleLittleEndianArchType, kCharSize, kMaxSafeIntegerUint64, kSmiHashMask};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::bits::CountLeadingZeros_usize_64;
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::src::init::v8::V8;
use crate::src::objects::string::StringCharacterStream;
use crate::src::strings::char_predicates::IsDecimalDigit;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedScope {
    pub start_: f64,
    pub result_: *mut f64,
}

impl rt::Destroy for TimedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimedScope) { TimedScope::dtor(this) }
}

impl TimedScope {
    #[inline]
    pub unsafe fn new(result: *mut f64) -> Self { Self { start_: Self::TimestampMs(), result_: result } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).result_ = Self::TimestampMs() - (*this).start_; }

    #[inline]
    pub unsafe fn TimestampMs() -> f64 {
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(this_1)
            * TimeConstants::kMillisecondsPerSecond as f64
    }
}

pub unsafe fn TryAddArrayIndexChar_u8(index: *mut u32, c: u8) -> bool {
    let d = (c as i32).wrapping_sub(b'0' as i32);
    // The maximum index is 4294967294; for the computation below to not
    // exceed that, the previous index value must be <= 429496729 if d <= 4,
    // or <= 429496728 if d >= 5. The (d+3)>>3 computation is a branch-free
    // way to express that.
    if *index > 429496729u32.wrapping_sub((d.wrapping_add(3) >> 3) as u32) {
        return false;
    }
    *index = (*index).wrapping_mul(10).wrapping_add(d as u32);
    true
}

pub unsafe fn TryAddArrayIndexChar_u32(index: *mut u32, c: u32) -> bool {
    let d = c.wrapping_sub(b'0' as u32) as i32;
    // The maximum index is 4294967294; for the computation below to not
    // exceed that, the previous index value must be <= 429496729 if d <= 4,
    // or <= 429496728 if d >= 5. The (d+3)>>3 computation is a branch-free
    // way to express that.
    if *index > 429496729u32.wrapping_sub((d.wrapping_add(3) >> 3) as u32) {
        return false;
    }
    *index = (*index).wrapping_mul(10).wrapping_add(d as u32);
    true
}

pub unsafe fn TryAddArrayIndexChar_u16(index: *mut u32, c: u16) -> bool {
    let d = (c as i32).wrapping_sub(b'0' as i32);
    // The maximum index is 4294967294; for the computation below to not
    // exceed that, the previous index value must be <= 429496729 if d <= 4,
    // or <= 429496728 if d >= 5. The (d+3)>>3 computation is a branch-free
    // way to express that.
    if *index > 429496729u32.wrapping_sub((d.wrapping_add(3) >> 3) as u32) {
        return false;
    }
    *index = (*index).wrapping_mul(10).wrapping_add(d as u32);
    true
}

pub unsafe fn TryAddIntegerIndexChar_u32(index: *mut usize, c: u32) -> bool {
    let d = c.wrapping_sub(b'0' as u32) as i32;
    *index = (*index).wrapping_mul(10).wrapping_add(d as usize);
    *index <= kMaxSafeIntegerUint64
}

/// {index_t} is meant to be {uint32_t} or {size_t}.
pub unsafe fn StringToIndex_OneByteStringStream_u32_0(stream: *mut OneByteStringStream, index: *mut u32) -> bool {
    let ch = OneByteStringStream::GetNext(stream);
    // If the string begins with a '0' character, it must only consist
    // of it to be a legal array index.
    if ch == b'0' as u16 {
        *index = 0;
        return !OneByteStringStream::HasMore(stream);
    }
    // Convert string to uint32 array index; character by character.
    if !IsDecimalDigit(ch as u32) {
        return false;
    }
    let d = (ch as i32).wrapping_sub(b'0' as i32);
    let mut result = d as u32;
    while OneByteStringStream::HasMore(stream) {
        // Clang on Mac doesn't think that size_t and uint*_t should be
        // implicitly convertible.
        let c = OneByteStringStream::GetNext(stream) as u32;
        if !IsDecimalDigit(c) {
            return false;
        }
        if size_of::<u32>() == 8 {
            if !TryAddIntegerIndexChar_u32(&raw mut result as *mut usize, c) {
                return false;
            }
        } else {
            // Either mode is fine here.
            if !TryAddArrayIndexChar_u32(&raw mut result, c) {
                return false;
            }
        }
    }
    *index = result;
    true
}

pub unsafe fn StringToIndex_StringCharacterStream_u32_0(stream: *mut StringCharacterStream, index: *mut u32) -> bool {
    let ch = StringCharacterStream::GetNext(stream);
    // If the string begins with a '0' character, it must only consist
    // of it to be a legal array index.
    if ch == b'0' as u16 {
        *index = 0;
        return !StringCharacterStream::HasMore(stream);
    }
    // Convert string to uint32 array index; character by character.
    if !IsDecimalDigit(ch as u32) {
        return false;
    }
    let d = (ch as i32).wrapping_sub(b'0' as i32);
    let mut result = d as u32;
    while StringCharacterStream::HasMore(stream) {
        // Clang on Mac doesn't think that size_t and uint*_t should be
        // implicitly convertible.
        let c = StringCharacterStream::GetNext(stream) as u32;
        if !IsDecimalDigit(c) {
            return false;
        }
        if size_of::<u32>() == 8 {
            if !TryAddIntegerIndexChar_u32(&raw mut result as *mut usize, c) {
                return false;
            }
        } else {
            // Either mode is fine here.
            if !TryAddArrayIndexChar_u32(&raw mut result, c) {
                return false;
            }
        }
    }
    *index = result;
    true
}

pub unsafe fn StringToIndex_StringCharacterStream_usize_1(
    stream: *mut StringCharacterStream,
    index: *mut usize,
) -> bool {
    let ch = StringCharacterStream::GetNext(stream);
    // If the string begins with a '0' character, it must only consist
    // of it to be a legal array index.
    if ch == b'0' as u16 {
        *index = 0;
        return !StringCharacterStream::HasMore(stream);
    }
    // Convert string to uint32 array index; character by character.
    if !IsDecimalDigit(ch as u32) {
        return false;
    }
    let d = (ch as i32).wrapping_sub(b'0' as i32);
    let mut result = d as usize;
    while StringCharacterStream::HasMore(stream) {
        // Clang on Mac doesn't think that size_t and uint*_t should be
        // implicitly convertible.
        let c = StringCharacterStream::GetNext(stream) as u32;
        if !IsDecimalDigit(c) {
            return false;
        }
        if size_of::<usize>() == 8 {
            if !TryAddIntegerIndexChar_u32(&raw mut result, c) {
                return false;
            }
        } else {
            // Either mode is fine here.
            if !TryAddArrayIndexChar_u32(&raw mut result as *mut u32, c) {
                return false;
            }
        }
    }
    *index = result;
    true
}

pub unsafe fn op_shl(os: *mut ostream, slot: FeedbackSlot) -> *mut ostream {
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), slot.id_)
}

pub unsafe fn op_shl_BytecodeOffset(os: *mut ostream, id: BytecodeOffset) -> *mut ostream {
    ostream::op_shl_i32(os, id.id_)
}

pub unsafe fn PrintF(format: *const i8, va_: rt::Varargs) {
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::VPrint(format, &raw mut arguments as *mut __va_list_tag);
}

pub unsafe fn PrintF__IO_FILE_ptr(out: *mut _IO_FILE, format: *const i8, va_: rt::Varargs) {
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::VFPrint(out, format, &raw mut arguments as *mut __va_list_tag);
}

/// Prepends the current process ID to the output.
pub unsafe fn PrintPID(format: *const i8, va_: rt::Varargs) {
    OS::Print(c"[%d] ".as_ptr(), rt::va!(OS::GetCurrentProcessId()));
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::VPrint(format, &raw mut arguments as *mut __va_list_tag);
}

/// Prepends the current process ID and given isolate pointer to the output.
pub unsafe fn PrintIsolate(isolate: *mut rt::c_void, format: *const i8, va_: rt::Varargs) {
    OS::Print(c"[%d:%p] ".as_ptr(), rt::va!(OS::GetCurrentProcessId(), isolate));
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::VPrint(format, &raw mut arguments as *mut __va_list_tag);
}

/// Read a line of characters after printing the prompt to stdout. The resulting
/// char* needs to be disposed off with DeleteArray by the caller.
pub unsafe fn ReadLine(prompt: *const i8) -> *mut i8 {
    let mut result: *mut i8 = std::ptr::null_mut::<i8>();
    rt::local!(line_buf, [i8; 256]);
    let mut offset: usize = 0;
    let mut keep_going = true;
    rt::fprintf(*stdout.p(), c"%s".as_ptr(), rt::va!(prompt));
    fflush(*stdout.p());
    while keep_going {
        if fgets(line_buf as *mut i8, size_of::<[i8; 256]>() as i32, *stdin.p()).is_null() {
            // fgets got an error. Just give up.
            if !result.is_null() {
                internal_DeleteArray_T_63_f1433::<i8>(result);
            }
            return std::ptr::null_mut::<i8>();
        }
        let mut len: usize = rt::strlen(line_buf as *const i8);
        if len > 1
            && *(line_buf as *mut i8).add(len.wrapping_sub(2)) == 92
            && *(line_buf as *mut i8).add(len.wrapping_sub(1)) as u8 == b'\n'
        {
            // When we read a line that ends with a "\" we remove the escape and
            // append the remainder.
            *(line_buf as *mut i8).add(len.wrapping_sub(2)) = b'\n' as i8;
            *(line_buf as *mut i8).add(len.wrapping_sub(1)) = 0;
            len = len.wrapping_sub(1);
        } else if len > 0 && *(line_buf as *mut i8).add(len.wrapping_sub(1)) as u8 == b'\n' {
            // Since we read a new line we are done reading the line. This
            // will exit the loop after copying this buffer into the result.
            keep_going = false;
        }
        if result.is_null() {
            // Allocate the initial result and make room for the terminating '\0'
            result = NewArray::<i8>(len.wrapping_add(1));
        } else {
            // Allocate a new result with enough room for the new addition.
            let new_len = offset.wrapping_add(len).wrapping_add(1);
            let new_result = NewArray::<i8>(new_len);
            // Copy the existing input into the new array and set the new
            // array as the result.
            rt::memcpy(
                new_result as *mut rt::c_void,
                result as *const rt::c_void,
                offset.wrapping_mul(kCharSize as usize),
            );
            internal_DeleteArray_T_63_f1433::<i8>(result);
            result = new_result;
        }
        // Copy the newly read line into the result.
        rt::memcpy(
            result.add(offset) as *mut rt::c_void,
            line_buf as *const rt::c_void,
            len.wrapping_mul(kCharSize as usize),
        );
        offset = offset.wrapping_add(len);
    }
    *result.add(offset) = 0;
    result
}

pub unsafe fn ReadCharsFromFile__IO_FILE_ptr(
    ret: *mut vector_i8,
    file: *mut _IO_FILE,
    exists: *mut bool,
    verbose: bool,
    filename: *const i8,
) {
    if file.is_null() || fseek(file, 0, 2) != 0 {
        if verbose {
            OS::PrintError(c"Cannot read from file %s.\n".as_ptr(), rt::va!(filename));
        }
        *exists = false;
        *ret = vector_i8::new();
        return;
    }
    // Get the size of the file and rewind it.
    let size = ftell(file);
    rewind(file);
    rt::local!(result, vector_i8);
    vector_i8::__Cr_ctor_usize_791fc(result, size as usize);
    let _result = rt::guard(result);
    let mut i: isize = 0;
    while i < size && feof(file) == 0 {
        let read = fread(vector_i8::data(result).offset(i) as *mut rt::c_void, 1, size.wrapping_sub(i) as usize, file)
            as isize;
        if read != size.wrapping_sub(i) && ferror(file) != 0 {
            Fclose(file);
            *exists = false;
            *ret = vector_i8::new();
            return;
        }
        i = i.wrapping_add(read);
    }
    *exists = true;
    *ret = vector_i8::__Cr_new_T_8c437(result);
}

pub unsafe fn ReadCharsFromFile(ret: *mut vector_i8, filename: *const i8, exists: *mut bool, verbose: bool) {
    let file = OS::FOpen(filename, c"rb".as_ptr());
    ReadCharsFromFile__IO_FILE_ptr(ret, file, exists, verbose, filename);
    let _result = rt::guard(ret);
    if !file.is_null() {
        Fclose(file);
    }
    core::mem::forget(_result);
}

pub unsafe fn VectorToString(ret: *mut basic_string<i8>, chars: *const vector_i8) {
    if vector_i8::empty(chars) {
        <basic_string<i8>>::ctor(ret);
        return;
    }
    <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
        ret,
        vector_i8::begin_const(chars),
        vector_i8::end_const(chars),
        rt::zeroed!(allocator<i8>),
    );
}

pub unsafe fn WriteCharsToFile(mut str_: *const i8, size: i32, f: *mut _IO_FILE) -> i32 {
    let mut total: i32 = 0;
    while total < size {
        let write = fwrite(str_ as *const rt::c_void, 1, size.wrapping_sub(total) as usize, f) as i32;
        if write == 0 {
            return total;
        }
        total = total.wrapping_add(write);
        str_ = str_.offset(write as isize);
    }
    total
}

pub unsafe fn ReadFile(ret: *mut basic_string<i8>, filename: *const i8, exists: *mut bool, verbose: bool) {
    rt::local!(result, vector_i8);
    ReadCharsFromFile(result, filename, exists, verbose);
    let _result = rt::guard(result);
    VectorToString(ret, result);
}

pub unsafe fn ReadFile__IO_FILE_ptr(ret: *mut basic_string<i8>, file: *mut _IO_FILE, exists: *mut bool, verbose: bool) {
    rt::local!(result, vector_i8);
    ReadCharsFromFile__IO_FILE_ptr(result, file, exists, verbose, rt::EMPTY.as_ptr());
    let _result = rt::guard(result);
    VectorToString(ret, result);
}

/// Write size chars from str to the file given by filename.
/// The file is overwritten. Returns the number of chars written.
pub unsafe fn WriteChars(filename: *const i8, str_: *const i8, size: i32, verbose: bool) -> i32 {
    let f = OS::FOpen(filename, c"wb".as_ptr());
    if f.is_null() {
        if verbose {
            OS::PrintError(c"Cannot open file %s for writing.\n".as_ptr(), rt::va!(filename));
        }
        return 0;
    }
    let written = WriteCharsToFile(str_, size, f);
    Fclose(f);
    written
}

/// Write size bytes to the file given by filename.
/// The file is overwritten. Returns the number of bytes written.
pub unsafe fn WriteBytes(filename: *const i8, bytes: *const u8, size: i32, verbose: bool) -> i32 {
    let str_ = bytes as *const i8;
    WriteChars(filename, str_, size, verbose)
}

/// Returns false iff d is NaN, +0, or -0.
pub unsafe fn DoubleToBoolean(d: f64) -> bool {
    let u = IeeeDoubleLittleEndianArchType { d };
    if u.exp() == 2047 {
        // Detect NaN for IEEE double precision floating point.
        if (u.man_low() | u.man_high()) != 0 {
            return false;
        }
    }
    if u.exp() == 0 {
        // Detect +0, and -0 for IEEE double precision floating point.
        if (u.man_low() | u.man_high()) == 0 {
            return false;
        }
    }
    true
}

/// V8 forbids to inline it, so that the address is below the whole frame of the caller. Here it is somewhere in that frame. The limits that V8 compares it with leave tens of
/// kilobytes to the end of the stack, more than any of our frames has, and the parsers ask before each expression: a call would also cost the registers and all that was loaded.
#[inline(always)]
pub unsafe fn GetCurrentStackPosition() -> usize {
    if cfg!(sanitizer) {
        return rt::frame_address().addr(); // AddressSanitizer has variables on a stack of its own
    }
    let here = std::mem::MaybeUninit::<usize>::uninit();
    (&raw const here).addr()
}

/// The filter is a pattern that matches function names in this way:
///   "*"      all; the default
///   "-"      all but the top-level function
///   "-name"  all but the function "name"
///   ""       only the top-level function
///   "name"   only the function "name"
///   "name*"  only functions starting with "name"
///   "~"      none; the tilde is not an identifier
pub unsafe fn PassesFilter(
    name: basic_string_view<i8, char_traits_i8>,
    filter: basic_string_view<i8, char_traits_i8>,
) -> bool {
    if filter.empty() {
        return name.empty();
    }
    let mut filter_it = filter.begin();
    let mut positive_filter = true;
    if *filter_it.op_deref() as u8 == b'-' {
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut filter_it);
        positive_filter = false;
    }
    if __Cr_op_eq_T_T_1f82b::<i8>(filter_it, filter.end()) {
        return !name.empty();
    }
    if *filter_it.op_deref() as u8 == b'*' {
        return positive_filter;
    }
    if *filter_it.op_deref() as u8 == b'~' {
        return !positive_filter;
    }
    let prefix_match = *filter.op_index(filter.size().wrapping_sub(1)) as u8 == b'*';
    let mut min_match_length = filter.size();
    if !positive_filter {
        min_match_length = min_match_length.wrapping_sub(1); // Subtract 1 for leading '-'.
    }
    if prefix_match {
        min_match_length = min_match_length.wrapping_sub(1); // Subtract 1 for trailing '*'.
    }
    if name.size() < min_match_length {
        return !positive_filter;
    }
    let res = mismatch_5ce0(filter_it, filter.end(), name.begin(), name.end());
    if __Cr_op_eq_T_T_1f82b::<i8>(res.first, filter.end()) {
        if __Cr_op_eq_T_T_1f82b::<i8>(res.second, name.end()) {
            // The strings match, so {name} passes if we have a {positive_filter}.
            return positive_filter;
        }
        // {name} is longer than the filter, so {name} passes if we don't have a
        // {positive_filter}.
        return !positive_filter;
    }
    if *res.first.op_deref() as u8 == b'*' {
        // We matched up to the wildcard, so {name} passes if we have a
        // {positive_filter}.
        return positive_filter;
    }
    // We don't match, so {name} passes if we don't have a {positive_filter}.
    !positive_filter
}

// ----------------------------------------------------------------------------
// General helper functions

pub unsafe fn ArithmeticShiftRight_i32(x: i32, shift: i32) -> i32 {
    if x < 0 {
        // Right shift of signed values is implementation defined. Simulate a
        // true arithmetic right shift by adding leading sign bits.
        let mask: u32 = !(!0u32).wrapping_shr(shift as u32);
        ((x as u32).wrapping_shr(shift as u32) | mask) as i32
    } else {
        x.wrapping_shr(shift as u32)
    }
}

/// Returns the maximum of the two parameters according to JavaScript semantics.
pub unsafe fn JSMax_f64(x: f64, y: f64) -> f64 {
    if isnan_f64(x) {
        return x;
    }
    if isnan_f64(y) {
        return y;
    }
    if signbit_void_f64(x) < signbit_void_f64(y) {
        return x;
    }
    if x > y { x } else { y }
}

pub unsafe fn JSMax_f32(x: f32, y: f32) -> f32 {
    if isnan(x) {
        return x;
    }
    if isnan(y) {
        return y;
    }
    if signbit_void(x) < signbit_void(y) {
        return x;
    }
    if x > y { x } else { y }
}

/// Returns the maximum of the two parameters according to JavaScript semantics.
pub unsafe fn JSMin_f64(x: f64, y: f64) -> f64 {
    if isnan_f64(x) {
        return x;
    }
    if isnan_f64(y) {
        return y;
    }
    if signbit_void_f64(x) < signbit_void_f64(y) {
        return y;
    }
    if x > y { y } else { x }
}

pub unsafe fn JSMin_f32(x: f32, y: f32) -> f32 {
    if isnan(x) {
        return x;
    }
    if isnan(y) {
        return y;
    }
    if signbit_void(x) < signbit_void(y) {
        return y;
    }
    if x > y { y } else { x }
}

/// Returns the absolute value of its argument.
pub unsafe fn Abs_i32(a: i32) -> u32 {
    // This is a branch-free implementation of the absolute value function and is
    // described in Warren's "Hacker's Delight", chapter 2. It avoids undefined
    // behavior with the arithmetic negation operation on signed values as well.
    let x = a as u32;
    let y = a.wrapping_shr((size_of::<i32>() * 8 - 1) as u32) as u32;
    (x ^ y).wrapping_sub(y)
}

pub unsafe fn Abs_isize(a: isize) -> usize {
    // This is a branch-free implementation of the absolute value function and is
    // described in Warren's "Hacker's Delight", chapter 2. It avoids undefined
    // behavior with the arithmetic negation operation on signed values as well.
    let x = a as usize;
    let y = a.wrapping_shr((size_of::<isize>() * 8 - 1) as u32) as usize;
    (x ^ y).wrapping_sub(y)
}

#[inline]
pub unsafe fn Modulo(x: f64, y: f64) -> f64 { rt::math::fmod(x, y) }

pub unsafe fn SaturateAdd_u16(a: u16, b: u16) -> u16 {
    if a as i32 > (u16::MAX as i32).wrapping_sub(b as i32) {
        return u16::MAX;
    }
    a.wrapping_add(b)
}

// ----------------------------------------------------------------------------
// Hash function.

/// Smi-payload-sized integer hashes. Mask the canonical hash from
/// base::hash32 / base::hash64 with kSmiHashMask so the result is a
/// non-negative Smi payload, safe to pass to Smi::FromInt. Use only when the
/// result will actually be stored as a Smi field; for bucket-modulo or
/// comparison use base::hash32 / base::hash64 directly to preserve entropy.
#[inline]
pub unsafe fn SmiHash32(key: u32) -> u32 { hash32(key) & kSmiHashMask }

#[inline]
pub unsafe fn SmiHash64(key: usize) -> u32 { hash64(key) as u32 & kSmiHashMask }

/// TODO(jgruber): Rename to reveal Smi-masking (e.g. SmiHashWithSeed).
#[inline]
pub unsafe fn ComputeSeededHash(key: u32, seed: usize) -> u32 { SmiHash64(key as usize ^ seed) }

/// TODO(jgruber): Rename to reveal Smi-masking (e.g. SmiHashPointer).
#[inline]
pub unsafe fn ComputePointerHash(ptr: *mut rt::c_void) -> u32 { SmiHash32(ptr as usize as u32) }

/// TODO(jgruber): Rename to reveal Smi-masking (e.g. SmiHashAddress).
#[inline]
pub unsafe fn ComputeAddressHash(address: usize) -> u32 { SmiHash32((address & 0xFFFFFFFF) as u32) }

/// A pointer that can only be set once and doesn't allow NULL values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOncePointer<T, U = *const T> {
    pub pointer_: U,
    pub _of: std::marker::PhantomData<T>,
}

impl SetOncePointer<Operator> {
    #[inline]
    pub unsafe fn internal_new_1aefd() -> Self {
        Self { pointer_: std::ptr::null::<Operator>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_is_set_const_6db27(self) -> bool { !self.pointer_.is_null() }
}

impl SetOncePointer<Node, *mut Node> {
    #[inline]
    pub unsafe fn internal_new_4c5be() -> Self {
        Self { pointer_: std::ptr::null_mut::<Node>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_is_set_const_c61d0(self) -> bool { !self.pointer_.is_null() }
}

impl<T: Copy, U: Copy> SetOncePointer<T, U> {
    #[inline]
    pub unsafe fn get(self) -> U { self.pointer_ }

    #[inline]
    pub unsafe fn set(this: *mut Self, value: U) { (*this).pointer_ = value; }
}

#[inline(always)]
pub unsafe fn SimdMemEqual_u8_usize(lhs: *const u8, rhs: *const u8, count: usize, order: usize) -> bool {
    if order == 5 {
        // count: [17, 32]
        // Utilize more simd registers for better pipelining.
        let lhs128_start: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(lhs as *const rt::x86::__m128i);
        let lhs128_end: rt::x86::__m128i =
            rt::x86::_mm_lddqu_si128(lhs.add(count).offset((size_of::<rt::x86::__m128i>() as isize).wrapping_neg())
                as *const rt::x86::__m128i);
        let rhs128_start: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(rhs as *const rt::x86::__m128i);
        let rhs128_end: rt::x86::__m128i =
            rt::x86::_mm_lddqu_si128(rhs.add(count).offset((size_of::<rt::x86::__m128i>() as isize).wrapping_neg())
                as *const rt::x86::__m128i);
        let res_start: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128_start, rhs128_start);
        let res_end: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128_end, rhs128_end);
        let res = ((rt::x86::_mm_movemask_epi8(res_start) << 16) | rt::x86::_mm_movemask_epi8(res_end)) as u32;
        return res == SimdMemEqual_u8_kSIMDMatched32Mask;
    }
    // count: [33, ...]
    let lhs128_unrolled: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(lhs as *const rt::x86::__m128i);
    let rhs128_unrolled: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(rhs as *const rt::x86::__m128i);
    let res_unrolled: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128_unrolled, rhs128_unrolled);
    let res_unrolled_mask = rt::x86::_mm_movemask_epi8(res_unrolled) as u16;
    if res_unrolled_mask != SimdMemEqual_u8_kSIMDMatched16Mask {
        return false;
    }
    let mut i = count % size_of::<rt::x86::__m128i>();
    while i < count {
        {
            let lhs128: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(lhs.add(i) as *const rt::x86::__m128i);
            let rhs128: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(rhs.add(i) as *const rt::x86::__m128i);
            let res: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128, rhs128);
            let res_mask = rt::x86::_mm_movemask_epi8(res) as u16;
            if res_mask != SimdMemEqual_u8_kSIMDMatched16Mask {
                return false;
            }
        }
        i = i.wrapping_add(size_of::<rt::x86::__m128i>());
    }
    true
}

pub const SimdMemEqual_u8_kSIMDMatched16Mask: u16 = 65535;

pub const SimdMemEqual_u8_kSIMDMatched32Mask: u32 = u32::MAX;

#[inline(always)]
pub unsafe fn OverlappingCompare_u32_u8(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    *(lhs as *const u32) == *(rhs as *const u32)
        && *(lhs.add(count).offset((size_of::<u32>() as isize).wrapping_neg()) as *const u32)
            == *(rhs.add(count).offset((size_of::<u32>() as isize).wrapping_neg()) as *const u32)
}

#[inline(always)]
pub unsafe fn OverlappingCompare_usize_u8(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    *(lhs as *const usize) == *(rhs as *const usize)
        && *(lhs.add(count).offset((size_of::<usize>() as isize).wrapping_neg()) as *const usize)
            == *(rhs.add(count).offset((size_of::<usize>() as isize).wrapping_neg()) as *const usize)
}

#[inline(always)]
pub unsafe fn OverlappingCompare_u16_u8(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    *(lhs as *const u16) == *(rhs as *const u16)
        && *(lhs.add(count).offset((size_of::<u16>() as isize).wrapping_neg()) as *const u16)
            == *(rhs.add(count).offset((size_of::<u16>() as isize).wrapping_neg()) as *const u16)
}

#[inline(always)]
pub unsafe fn SimdMemEqual_u8(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    if count == 0 {
        return true;
    }
    if count == 1 {
        return *lhs == *rhs;
    }
    let order: usize =
        (size_of::<usize>() * 8).wrapping_sub(CountLeadingZeros_usize_64(count.wrapping_sub(1)) as usize);
    match order {
        // count: [2, 2]
        1 => *(lhs as *const u16) == *(rhs as *const u16),
        // count: [3, 4]
        2 => OverlappingCompare_u16_u8(lhs, rhs, count),
        // count: [5, 8]
        3 => OverlappingCompare_u32_u8(lhs, rhs, count),
        // count: [9, 16]
        4 => OverlappingCompare_usize_u8(lhs, rhs, count),
        _ => SimdMemEqual_u8_usize(lhs, rhs, count, order),
    }
}

#[inline(always)]
pub unsafe fn WidenTwoBytesToU32(p: *const u8) -> u32 {
    let x = base_ReadUnalignedValue_u8_ptr_48_e18b9::<u16>(p) as u32;
    (x | (x << 8)) & 0x00FF00FF
}

#[inline(always)]
pub unsafe fn WidenFourBytesToU64(p: *const u8) -> usize {
    let mut x = base_ReadUnalignedValue_u8_ptr_48_e18b9::<u32>(p) as usize;
    x = (x | (x << 16)) & 0x0000FFFF0000FFFF;
    (x | (x << 8)) & 0x00FF00FF00FF00FF
}

#[inline(always)]
pub unsafe fn CompareOneAndTwoByteCharsFallback(one_byte: *const u8, two_byte: *const u16, length: usize) -> bool {
    if length >= CompareOneAndTwoByteCharsFallback_kSwarChunkSize {
        return WidenFourBytesToU64(one_byte)
            == base_ReadUnalignedValue_u8_ptr_48_e18b9::<usize>(two_byte as *const u8)
            && WidenFourBytesToU64(
                one_byte.add(length).offset((CompareOneAndTwoByteCharsFallback_kSwarChunkSize as isize).wrapping_neg()),
            ) == base_ReadUnalignedValue_u8_ptr_48_e18b9::<usize>(
                two_byte.add(length).offset((CompareOneAndTwoByteCharsFallback_kSwarChunkSize as isize).wrapping_neg())
                    as *const u8,
            );
    }
    if length >= 2 {
        return WidenTwoBytesToU32(one_byte) == base_ReadUnalignedValue_u8_ptr_48_e18b9::<u32>(two_byte as *const u8)
            && WidenTwoBytesToU32(one_byte.add(length).sub(2))
                == base_ReadUnalignedValue_u8_ptr_48_e18b9::<u32>(two_byte.add(length).sub(2) as *const u8);
    }
    length == 0 || *one_byte as i32 == *two_byte as i32
}

pub const CompareOneAndTwoByteCharsFallback_kSwarChunkSize: usize = 4;

// We intentionally use misaligned reads for the SIMD intrinsics below, disable
// alignment sanitization explicitly.

#[inline(always)]
pub unsafe fn CompareOneAndTwoByteChunk(ob: *const u8, tb: *const u16) -> bool {
    let ob8: rt::x86::__m128i = rt::x86::_mm_loadu_si64(ob as *const rt::c_void);
    let ob16: rt::x86::__m128i = rt::x86::_mm_unpacklo_epi8(ob8, rt::x86::_mm_setzero_si128());
    let tb16: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(tb as *const rt::x86::__m128i);
    let eq: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi16(ob16, tb16);
    rt::x86::_mm_movemask_epi8(eq) == 0xFFFF
}

#[inline(always)]
pub unsafe fn CompareOneAndTwoByteChars(one_byte: *const u8, two_byte: *const u16, length: usize) -> bool {
    if length < CompareOneAndTwoByteChars_kChunkSize {
        return CompareOneAndTwoByteCharsFallback(one_byte, two_byte, length);
    }
    let mut i: usize = 0;
    while i.wrapping_add(CompareOneAndTwoByteChars_kChunkSize) <= length {
        if !CompareOneAndTwoByteChunk(one_byte.add(i), two_byte.add(i)) {
            return false;
        }
        i = i.wrapping_add(CompareOneAndTwoByteChars_kChunkSize);
    }
    if i < length {
        return CompareOneAndTwoByteChunk(
            one_byte.add(length).offset((CompareOneAndTwoByteChars_kChunkSize as isize).wrapping_neg()),
            two_byte.add(length).offset((CompareOneAndTwoByteChars_kChunkSize as isize).wrapping_neg()),
        );
    }
    true
}

pub const CompareOneAndTwoByteChars_kChunkSize: usize = 8;

/// Compare 8bit/16bit chars to 8bit/16bit chars.
#[inline]
pub unsafe fn CompareCharsEqualUnsigned_u8_u8(lhs: *const u8, rhs: *const u8, chars: usize) -> bool {
    SimdMemEqual_u8(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqualUnsigned_u8_u16(lhs: *const u8, rhs: *const u16, chars: usize) -> bool {
    CompareOneAndTwoByteChars(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqualUnsigned_u16_u8(lhs: *const u16, rhs: *const u8, chars: usize) -> bool {
    CompareOneAndTwoByteChars(rhs, lhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqualUnsigned_u16_u16(lhs: *const u16, rhs: *const u16, chars: usize) -> bool {
    // memcmp compares byte-by-byte, but for equality it doesn't matter whether
    // two-byte char comparison is little- or big-endian.
    rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars.wrapping_mul(size_of::<u16>())) == 0
}

#[inline]
pub unsafe fn CompareCharsEqual_i8_u8(lhs: *const i8, rhs: *const u8, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u8_u8(lhs as *const u8, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_i8_u16(lhs: *const i8, rhs: *const u16, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u8_u16(lhs as *const u8, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_u8_i8(lhs: *const u8, rhs: *const i8, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u8_u8(lhs, rhs as *const u8, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_u8_u8(lhs: *const u8, rhs: *const u8, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u8_u8(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_u8_u16(lhs: *const u8, rhs: *const u16, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u8_u16(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_u16_i8(lhs: *const u16, rhs: *const i8, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u16_u8(lhs, rhs as *const u8, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_u16_u8(lhs: *const u16, rhs: *const u8, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u16_u8(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareCharsEqual_u16_u16(lhs: *const u16, rhs: *const u16, chars: usize) -> bool {
    CompareCharsEqualUnsigned_u16_u16(lhs, rhs, chars)
}

/// Compare 8bit/16bit chars to 8bit/16bit chars.
#[inline]
pub unsafe fn CompareCharsUnsigned_u8_u8(mut lhs: *const u8, mut rhs: *const u8, chars: usize) -> i32 {
    if size_of::<u8>() == size_of::<i8>() && size_of::<u8>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = (*lhs as i32).wrapping_sub(*rhs as i32);
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn CompareCharsUnsigned_u8_u16(mut lhs: *const u8, mut rhs: *const u16, chars: usize) -> i32 {
    if size_of::<u8>() == size_of::<i8>() && size_of::<u16>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = (*lhs as i32).wrapping_sub(*rhs as i32);
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn CompareCharsUnsigned_u16_u8(mut lhs: *const u16, mut rhs: *const u8, chars: usize) -> i32 {
    if size_of::<u16>() == size_of::<i8>() && size_of::<u8>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = (*lhs as i32).wrapping_sub(*rhs as i32);
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn CompareCharsUnsigned_u16_u16(mut lhs: *const u16, mut rhs: *const u16, chars: usize) -> i32 {
    if size_of::<u16>() == size_of::<i8>() && size_of::<u16>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = (*lhs as i32).wrapping_sub(*rhs as i32);
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn CompareChars_u8_u8(lhs: *const u8, rhs: *const u8, chars: usize) -> i32 {
    CompareCharsUnsigned_u8_u8(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareChars_u8_u16(lhs: *const u8, rhs: *const u16, chars: usize) -> i32 {
    CompareCharsUnsigned_u8_u16(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareChars_u16_u8(lhs: *const u16, rhs: *const u8, chars: usize) -> i32 {
    CompareCharsUnsigned_u16_u8(lhs, rhs, chars)
}

#[inline]
pub unsafe fn CompareChars_u16_u16(lhs: *const u16, rhs: *const u16, chars: usize) -> i32 {
    CompareCharsUnsigned_u16_u16(lhs, rhs, chars)
}

/// Check number width.
#[inline]
pub unsafe fn is_intn(x: isize, n: u32) -> bool {
    let limit: isize = 1isize.wrapping_shl(n.wrapping_sub(1));
    limit.wrapping_neg() <= x && x < limit
}

#[inline]
pub unsafe fn is_uintn(x: isize, n: u32) -> bool { x.wrapping_shr(n) == 0 }

#[inline]
pub unsafe fn truncate_to_intn_u8(x: u8, n: u32) -> u8 { x & (1i32.wrapping_shl(n) as u8).wrapping_sub(1) }

#[inline]
pub unsafe fn is_int32(x: isize) -> bool { is_intn(x, 32) }

#[inline]
pub unsafe fn is_int8(x: isize) -> bool { is_intn(x, 8) }

#[inline]
pub unsafe fn is_uint16_i32(x: i32) -> bool { is_uintn(x as isize, 16) }

#[inline]
pub unsafe fn is_uint31_usize(x: usize) -> bool { is_uintn(x as isize, 31) }

#[inline]
pub unsafe fn is_uint32_i32(x: i32) -> bool { is_uintn(x as isize, 32) }

#[inline]
pub unsafe fn is_uint32_isize(x: isize) -> bool { is_uintn(x, 32) }

#[inline]
pub unsafe fn is_uint8_i32(x: i32) -> bool { is_uintn(x as isize, 8) }

#[inline]
pub unsafe fn truncate_to_int3_u8(x: u8) -> u8 { truncate_to_intn_u8(x, 3) }

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSlot {
    pub id_: i32,
}

impl FeedbackSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { id_: Self::kInvalidSlot } }

    #[inline]
    pub unsafe fn new_i32(id: i32) -> Self { Self { id_: id } }

    #[inline]
    pub unsafe fn ToInt(self) -> i32 { self.id_ }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn IsInvalid(self) -> bool { self.id_ == Self::kInvalidSlot }

    #[inline]
    pub unsafe fn op_eq(self, that: Self) -> bool { self.id_ == that.id_ }
}

#[inline]
pub unsafe fn hash_value(slot: FeedbackSlot) -> usize { slot.ToInt() as usize }

impl FeedbackSlot {
    #[inline]
    pub unsafe fn WithOffset(self, offset: i32) -> Self { Self::new_i32(self.id_.wrapping_add(offset)) }

    pub const kInvalidSlot: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffset {
    pub id_: i32,
}

impl BytecodeOffset {
    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id_: id } }

    #[inline]
    pub unsafe fn ToInt(self) -> i32 { self.id_ }

    #[inline]
    pub unsafe fn None_() -> Self { Self::new(Self::kNoneId) }

    #[inline]
    pub unsafe fn IsNone(self) -> bool { self.id_ == Self::kNoneId }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.id_ == other.id_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.id_ != other.id_ }
}

#[inline(always)]
pub unsafe fn hash_value_BytecodeOffset(id: BytecodeOffset) -> usize {
    let h = rt::room!(hash<i32>);
    h.call_i32_ref(id.id_)
}

impl BytecodeOffset {
    pub const kNoneId: i32 = -1;

    /// Using 0 could disguise errors.
    /// Builtin continuations bailout ids start here. If you need to add a
    /// non-builtin BytecodeOffset, add it before this id so that this Id has the
    /// highest number.
    pub const kFirstBuiltinContinuationId: i32 = 1;
}

/// Zap the specified area with a specific byte pattern. This currently defaults
/// to int3 on x64 and ia32. On other architectures this will produce unspecified
/// instruction sequences.
/// TODO(jgruber): Better support for other architectures.
#[inline(always)]
pub unsafe fn ZapCode(addr: usize, size_in_bytes: usize) {
    rt::memset(addr as *mut rt::c_void, ZapCode_kZapByte, size_in_bytes);
}

pub const ZapCode_kZapByte: i32 = 0xCC;

#[inline]
pub unsafe fn RoundUpToPageSize(
    byte_length: usize,
    page_size: usize,
    max_allowed_byte_length: usize,
    pages: *mut usize,
) -> bool {
    // This check is needed, since the arithmetic in RoundUp only works when
    // byte_length is not too close to the size_t limit.
    if byte_length > max_allowed_byte_length {
        return false;
    }
    let bytes_wanted = RoundUp_usize(byte_length, page_size as isize);
    if bytes_wanted > max_allowed_byte_length {
        return false;
    }
    *pages = rt::div(bytes_wanted, page_size);
    true
}
