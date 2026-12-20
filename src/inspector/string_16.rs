// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-16.cc, src/inspector/string-16.h

use crate::imports::strtoll;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::{ArrayVector_i8_108, ArrayVector_i8_50};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b5047, __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_eea29,
};
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_u16_bd7c8;
use crate::src::copies::lib::__utility::pair::{make_pair_i32_i32, make_pair_usize_ref_usize};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_c6c82, vector_i8};
use crate::src::copies::lib::string::{op_add_u16_6043, op_cmp_u16_93a8, op_eq_u16_780d, u16string};
use crate::src::inspector::v8_string_conversions::{UTF16ToUTF8, UTF8ToUTF16};
use crate::src::numbers::conversions::{DoubleToPrecisionStringView, DoubleToStringView, IntToStringView};

pub unsafe fn isASCII(c: u16) -> bool { (c as i32 & !0x7F) == 0 }

pub unsafe fn isSpaceOrNewLine(c: u16) -> bool {
    isASCII(c) && c <= b' ' as u16 && (c == b' ' as u16 || (c <= 0xD && c >= 9))
}

pub unsafe fn charactersToInteger(characters: *const u16, length: usize, ok: *mut bool) -> isize {
    let mut buffer = vector_i8::new();
    let _buffer = rt::guard(&raw mut buffer);
    vector_i8::reserve(&raw mut buffer, length.wrapping_add(1));
    for i in 0..length {
        if !isASCII(*characters.add(i)) {
            if !ok.is_null() {
                *ok = false;
            }
            return 0;
        }
        vector_i8::__Cr_push_back_i8_ref_99950(&raw mut buffer, &mut (*characters.add(i) as i8));
    }
    vector_i8::__Cr_push_back_i8_ref_99950(&raw mut buffer, &mut 0);
    let mut endptr = std::ptr::null_mut::<i8>();
    let result = strtoll(vector_i8::data(&raw mut buffer), &raw mut endptr, 10) as isize;
    if !ok.is_null() {
        *ok = *endptr == 0;
    }
    result
}

impl String16 {
    pub unsafe fn v8_inspector_ctor_u16_ptr_usize_d7b1a(this: *mut Self, characters: *const u16, size: usize) {
        u16string::ctor_u16_ptr(&raw mut (*this).m_impl, characters, size, rt::zeroed!(__Cr_allocator_u16_bd7c8));
        (*this).hash_code = 0;
    }

    pub unsafe fn v8_inspector_ctor_u16_ptr_usize_a2aae(this: *mut Self, characters: *const u16, size: usize) {
        u16string::ctor_u16_ptr(&raw mut (*this).m_impl, characters, size, rt::zeroed!(__Cr_allocator_u16_bd7c8));
        (*this).hash_code = 0;
    }

    pub unsafe fn ctor_u16_ptr(this: *mut Self, characters: *const u16) {
        u16string::ctor_0(&raw mut (*this).m_impl, characters, rt::zeroed!(__Cr_allocator_u16_bd7c8));
        (*this).hash_code = 0;
    }

    pub unsafe fn ctor_i8_ptr(this: *mut Self, characters: *const i8) {
        Self::ctor_i8_ptr_usize(this, characters, rt::strlen(characters));
    }

    pub unsafe fn ctor_i8_ptr_usize(this: *mut Self, characters: *const i8, size: usize) {
        u16string::ctor_const_i8_ptr_0(
            &raw mut (*this).m_impl,
            characters,
            characters.add(size),
            rt::zeroed!(__Cr_allocator_u16_bd7c8),
        );
        (*this).hash_code = 0;
    }

    pub unsafe fn ctor_string_view(this: *mut Self, string: string_view) {
        Self::ctor_i8_ptr_usize(this, string.__Cr_data_const_6cc5d(), string.length());
    }

    pub unsafe fn v8_inspector_ctor_u16string_ref_09415(this: *mut Self, impl_: *const u16string) {
        u16string::__Cr_ctor_u16string_ref_91281(&raw mut (*this).m_impl, impl_);
        (*this).hash_code = 0;
    }

    pub unsafe fn v8_inspector_ctor_u16string_ref_a15d9(this: *mut Self, impl_: *mut u16string) {
        u16string::__Cr_ctor_u16string_ref_91281(&raw mut (*this).m_impl, impl_);
        (*this).hash_code = 0;
    }

    // static
    pub unsafe fn fromInteger(ret: *mut Self, number: i32) {
        rt::large!(arr, [i8; 50]);
        let buffer = ArrayVector_i8_50(arr);
        let str_ = IntToStringView(number, buffer);
        Self::ctor_string_view(ret, str_);
    }

    // static
    pub unsafe fn fromInteger_usize(ret: *mut Self, number: usize) {
        let kBufferSize: usize = 50;
        rt::large!(buffer, [i8; 50]);
        OS::SNPrintF(buffer as *mut i8, kBufferSize, c"%zu".as_ptr(), rt::va!(number));
        Self::ctor_i8_ptr(ret, buffer as *const i8);
    }

    // static
    pub unsafe fn fromInteger64(ret: *mut Self, number: isize) {
        rt::large!(buffer, [i8; 50]);
        OS::SNPrintF(buffer as *mut i8, size_of::<[i8; 50]>(), c"%ld".as_ptr(), rt::va!(number));
        Self::ctor_i8_ptr(ret, buffer as *const i8);
    }

    // static
    pub unsafe fn fromDouble(ret: *mut Self, number: f64) {
        rt::large!(arr, [i8; 50]);
        let buffer = ArrayVector_i8_50(arr);
        let str_ = DoubleToStringView(number, buffer);
        Self::ctor_string_view(ret, str_);
    }

    // static
    pub unsafe fn fromDouble_i32(ret: *mut Self, number: f64, precision: i32) {
        rt::large!(arr, [i8; 108]);
        let buffer = ArrayVector_i8_108(arr);
        let str_ = DoubleToPrecisionStringView(number, precision, buffer);
        Self::ctor_string_view(ret, str_);
    }

    pub unsafe fn toInteger64(this: *const Self, ok: *mut bool) -> isize {
        charactersToInteger(Self::characters16(this), Self::length(this), ok)
    }

    pub unsafe fn toInteger(this: *const Self, ok: *mut bool) -> i32 {
        let result = Self::toInteger64(this, ok);
        if !ok.is_null() && *ok {
            *ok = result <= i32::MAX as isize && result >= i32::MIN as isize;
        }
        result as i32
    }

    pub unsafe fn getTrimmedOffsetAndLength(this: *const Self) -> pair_usize_usize {
        if Self::length(this) == 0 {
            return pair_usize_usize::new_i32_i32_0(make_pair_i32_i32(0, 0));
        }
        let mut start: usize = 0;
        let mut end: usize = Self::length(this).wrapping_sub(1);
        // skip white space from start
        while start <= end && isSpaceOrNewLine(*Self::characters16(this).add(start)) {
            start = start.wrapping_add(1);
        }
        // only white space
        if start > end {
            return pair_usize_usize::new_i32_i32_0(make_pair_i32_i32(0, 0));
        }
        // skip white space from end
        while end != 0 && isSpaceOrNewLine(*Self::characters16(this).add(end)) {
            end = end.wrapping_sub(1);
        }
        make_pair_usize_ref_usize(start, end.wrapping_add(1).wrapping_sub(start))
    }

    pub unsafe fn stripWhiteSpace(ret: *mut Self, this: *const Self) {
        let offsetAndLength = Self::getTrimmedOffsetAndLength(this);
        if offsetAndLength.second == 0 {
            Self::ctor(ret);
            return;
        }
        if offsetAndLength.first == 0 && offsetAndLength.second == Self::length(this).wrapping_sub(1) {
            Self::v8_inspector_ctor_String16_ref_58ce5(ret, this);
            return;
        }
        Self::substring(ret, this, offsetAndLength.first, offsetAndLength.second);
    }
}

impl String16Builder {
    pub unsafe fn ctor(this: *mut Self) { (*this).m_buffer = __Cr_vector_u16_c6c82::new(); }

    pub unsafe fn append_String16_ref(this: *mut Self, s: *const String16) {
        __Cr_vector_u16_c6c82::__Cr_insert_const_u16_ptr_0___wrap_iter_const_u16_ptr_u16_ptr_u16_ptr_537_9f4b0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            String16::characters16(s),
            String16::characters16(s).add(String16::length(s)),
        );
    }

    pub unsafe fn append_u16(this: *mut Self, c: u16) {
        __Cr_vector_u16_c6c82::push_back(&raw mut (*this).m_buffer, &raw const c);
    }

    pub unsafe fn append(this: *mut Self, c: i8) {
        let u = c as u16;
        __Cr_vector_u16_c6c82::push_back(&raw mut (*this).m_buffer, &raw const u);
    }

    pub unsafe fn append_u16_ptr(this: *mut Self, characters: *const u16, length: usize) {
        __Cr_vector_u16_c6c82::__Cr_insert_const_u16_ptr_0___wrap_iter_const_u16_ptr_u16_ptr_u16_ptr_537_a5935(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            characters,
            characters.add(length),
        );
    }

    pub unsafe fn append_i8_ptr(this: *mut Self, characters: *const i8, length: usize) {
        __Cr_vector_u16_c6c82::insert_const_i8_ptr_0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            characters,
            characters.add(length),
        );
    }

    pub unsafe fn appendNumber(this: *mut Self, number: i32) {
        let kBufferSize: i32 = 12;
        rt::large!(buffer, [i8; 12]);
        let chars = OS::SNPrintF(buffer as *mut i8, kBufferSize as usize, c"%d".as_ptr(), rt::va!(number));
        __Cr_vector_u16_c6c82::insert_i8_ptr_0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn appendNumber_usize(this: *mut Self, number: usize) {
        let kBufferSize: i32 = 21;
        rt::large!(buffer, [i8; 21]);
        let chars = OS::SNPrintF(buffer as *mut i8, kBufferSize as usize, c"%zu".as_ptr(), rt::va!(number));
        __Cr_vector_u16_c6c82::insert_i8_ptr_0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn appendUnsignedAsHex_usize(this: *mut Self, number: usize) {
        let kBufferSize: i32 = 17;
        rt::large!(buffer, [i8; 17]);
        let chars = OS::SNPrintF(buffer as *mut i8, kBufferSize as usize, c"%016lx".as_ptr(), rt::va!(number));
        __Cr_vector_u16_c6c82::insert_i8_ptr_0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn appendUnsignedAsHex_u32(this: *mut Self, number: u32) {
        let kBufferSize: i32 = 9;
        rt::large!(buffer, [i8; 9]);
        let chars = OS::SNPrintF(buffer as *mut i8, kBufferSize as usize, c"%08x".as_ptr(), rt::va!(number));
        __Cr_vector_u16_c6c82::insert_i8_ptr_0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn appendUnsignedAsHex(this: *mut Self, number: u8) {
        let kBufferSize: i32 = 3;
        let mut buffer = rt::room!([i8; 3]);
        let chars =
            OS::SNPrintF(&raw mut buffer as *mut i8, kBufferSize as usize, c"%02x".as_ptr(), rt::va!(number as i32));
        __Cr_vector_u16_c6c82::insert_i8_ptr_0(
            &raw mut (*this).m_buffer,
            __Cr___wrap_iter_const_u16_ptr_b5047::new_u16_ptr_0(__Cr_vector_u16_c6c82::end(&raw mut (*this).m_buffer)),
            &raw mut buffer as *mut i8,
            (&raw mut buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn toString(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_u16_ptr_usize_d7b1a(
            ret,
            __Cr_vector_u16_c6c82::data(&raw mut (*this).m_buffer),
            __Cr_vector_u16_c6c82::size(&raw const (*this).m_buffer),
        );
    }

    pub unsafe fn reserveCapacity(this: *mut Self, capacity: usize) {
        __Cr_vector_u16_c6c82::reserve(&raw mut (*this).m_buffer, capacity);
    }
}

impl String16 {
    pub unsafe fn fromUTF8(ret: *mut Self, stringStart: *const i8, length: usize) {
        {
            rt::temp!(t_1, u16string);
            UTF8ToUTF16(t_1.p(), stringStart, length);
            Self::v8_inspector_ctor_u16string_ref_a15d9(ret, t_1.live());
        }
    }

    pub unsafe fn v8_inspector_fromUTF16LE_u16_ptr_usize_b8ea7(ret: *mut Self, stringStart: *const u16, length: usize) {
        // No need to do anything on little endian machines.
        Self::v8_inspector_ctor_u16_ptr_usize_d7b1a(ret, stringStart, length);
    }

    pub unsafe fn v8_inspector_fromUTF16LE_u16_ptr_usize_0f751(ret: *mut Self, stringStart: *const u16, length: usize) {
        Self::v8_inspector_fromUTF16LE_u16_ptr_usize_b8ea7(ret, stringStart, length);
    }

    pub unsafe fn utf8(ret: *mut string, this: *const Self) {
        UTF16ToUTF8(ret, u16string::data_const(&raw const (*this).m_impl), u16string::size(&raw const (*this).m_impl));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String16 {
    pub m_impl: u16string,
    pub hash_code: usize,
}

impl rt::Destroy for String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut String16) { String16::dtor(this) }
}

impl String16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { u16string::dtor(&raw mut (*this).m_impl); }

    pub const kNotFound: usize = usize::MAX;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        u16string::ctor(&raw mut (*this).m_impl);
        (*this).hash_code = 0;
    }

    #[inline]
    pub unsafe fn v8_inspector_ctor_String16_ref_58ce5(this: *mut Self, p1: *const Self) {
        u16string::__Cr_ctor_u16string_ref_91281(&raw mut (*this).m_impl, &raw const (*p1).m_impl);
        (*this).hash_code = (*(p1 as *mut Self)).hash_code;
    }

    #[inline]
    pub unsafe fn v8_inspector_ctor_String16_ref_63135(this: *mut Self, p1: *mut Self) {
        u16string::__Cr_ctor_u16string_ref_71e14(&raw mut (*this).m_impl, &raw mut (*p1).m_impl);
        (*this).hash_code = (*p1).hash_code;
    }

    #[inline]
    pub unsafe fn v8_inspector_op_assign_String16_ref_1bcf5(this: *mut Self, p1: *const Self) -> *mut Self {
        u16string::__Cr_op_assign_u16string_ref_4dff5(&raw mut (*this).m_impl, &raw const (*p1).m_impl);
        (*this).hash_code = (*(p1 as *mut Self)).hash_code;
        this
    }

    #[inline]
    pub unsafe fn v8_inspector_op_assign_String16_ref_3cee2(this: *mut Self, p1: *mut Self) -> *mut Self {
        u16string::__Cr_op_assign_u16string_ref_b3287(&raw mut (*this).m_impl, &raw mut (*p1).m_impl);
        (*this).hash_code = (*p1).hash_code;
        this
    }

    #[inline]
    pub unsafe fn characters16(this: *const Self) -> *const u16 { u16string::c_str(&raw const (*this).m_impl) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { u16string::length(&raw const (*this).m_impl) }

    #[inline]
    pub unsafe fn isEmpty(this: *const Self) -> bool { u16string::length(&raw const (*this).m_impl) == 0 }

    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> u16 {
        *u16string::op_index_const(&raw const (*this).m_impl, index)
    }

    #[inline]
    pub unsafe fn substring(ret: *mut Self, this: *const Self, pos: usize, len: usize) {
        {
            rt::temp!(t_1, u16string);
            u16string::substr(t_1.p(), &raw const (*this).m_impl, pos, len);
            Self::v8_inspector_ctor_u16string_ref_a15d9(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn find_String16_ref(this: *const Self, str_: *const Self, start: usize) -> usize {
        u16string::find_u16string_ref(&raw const (*this).m_impl, &raw const (*str_).m_impl, start)
    }

    #[inline]
    pub unsafe fn reverseFind(this: *const Self, str_: *const Self, start: usize) -> usize {
        u16string::rfind(&raw const (*this).m_impl, &raw const (*str_).m_impl, start)
    }

    #[inline]
    pub unsafe fn find(this: *const Self, c: u16, start: usize) -> usize {
        u16string::find(&raw const (*this).m_impl, c, start)
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        if (*(this as *mut Self)).hash_code == 0 {
            let mut begin_1 = u16string::begin(&raw const (*this).m_impl);
            let end_1 = u16string::end(&raw const (*this).m_impl);
            while !__Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_eea29(begin_1, end_1) {
                let c = *begin_1.op_deref() as i8;
                (*(this as *mut Self)).hash_code =
                    31usize.wrapping_mul((*(this as *mut Self)).hash_code).wrapping_add(c as usize);
                __Cr___wrap_iter_const_u16_ptr_b5047::op_inc(&raw mut begin_1);
            }
            // Map hash code 0 to 1. This double the number of hash collisions for 1,
            // but avoids recomputing the hash code.
            if (*(this as *mut Self)).hash_code == 0 {
                (*(this as *mut Self)).hash_code = (*(this as *mut Self)).hash_code.wrapping_add(1);
            }
        }
        (*(this as *mut Self)).hash_code
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_u16_780d(&raw const (*this).m_impl, &raw const (*other).m_impl)
    }

    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_u16_93a8(&raw const (*this).m_impl, &raw const (*other).m_impl),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        !op_eq_u16_780d(&raw const (*this).m_impl, &raw const (*other).m_impl)
    }

    #[inline]
    pub unsafe fn op_add(ret: *mut Self, this: *const Self, other: *const Self) {
        {
            rt::temp!(t_1, u16string);
            op_add_u16_6043(t_1.p(), &raw const (*this).m_impl, &raw const (*other).m_impl);
            Self::v8_inspector_ctor_u16string_ref_a15d9(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        u16string::op_add_assign_u16string_ref(&raw mut (*this).m_impl, &raw const (*other).m_impl);
        this
    }
}

#[inline]
pub unsafe fn op_add(ret: *mut String16, a: *const i8, b: *const String16) {
    {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), a);
        String16::op_add(ret, t_1.live(), b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String16Builder {
    pub m_buffer: __Cr_vector_u16_c6c82,
}

impl rt::Destroy for String16Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut String16Builder) { String16Builder::dtor(this) }
}

impl String16Builder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_u16_c6c82::dtor(&raw mut (*this).m_buffer); }

    #[inline]
    pub unsafe fn appendAll_i8_String16_i8(this: *mut Self, first: i8, rest: *mut String16, rest_3: i8) {
        Self::append(this, first);
        {
            rt::temp!(t_1, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), rest);
            Self::appendAll_String16_i8(this, t_1.live(), rest_3);
        }
    }

    #[inline]
    pub unsafe fn appendAll_u16(this: *mut Self, first: u16) { Self::append_u16(this, first); }

    #[inline]
    pub unsafe fn appendAll_i8(this: *mut Self, first: i8) { Self::append(this, first); }

    #[inline]
    pub unsafe fn appendAll_const_i8_ptr_String16_i8(
        this: *mut Self,
        first: *const i8,
        rest: *mut String16,
        rest_3: i8,
    ) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), first);
            Self::append_String16_ref(this, t_1.live());
        }
        {
            rt::temp!(t_2, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), rest);
            Self::appendAll_String16_i8(this, t_2.live(), rest_3);
        }
    }

    #[inline]
    pub unsafe fn appendAll_const_i8_ptr_0ae6(
        this: *mut Self,
        first: *const i8,
        rest: *mut String16,
        rest_3: *const i8,
        rest_4: *mut String16,
    ) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), first);
            Self::append_String16_ref(this, t_1.live());
        }
        {
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), rest);
            Self::appendAll_String16_const_i8_ptr_String16(this, t_2.live(), rest_3, {
                String16::v8_inspector_ctor_String16_ref_58ce5(t_3.p(), rest_4);
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn appendAll_const_i8_ptr_718b(
        this: *mut Self,
        first: *const i8,
        rest: *mut String16,
        rest_3: *const i8,
    ) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), first);
            Self::append_String16_ref(this, t_1.live());
        }
        {
            rt::temp!(t_2, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), rest);
            Self::appendAll_String16_const_i8_ptr(this, t_2.live(), rest_3);
        }
    }

    #[inline]
    pub unsafe fn appendAll_const_i8_ptr_String16(this: *mut Self, first: *const i8, rest: *mut String16) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), first);
            Self::append_String16_ref(this, t_1.live());
        }
        {
            rt::temp!(t_2, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), rest);
            Self::appendAll_String16(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn appendAll_const_i8_ptr(this: *mut Self, first: *const i8) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), first);
            Self::append_String16_ref(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn appendAll_String16_i8_String16_i8(
        this: *mut Self,
        first: *mut String16,
        rest: i8,
        rest_3: *mut String16,
        rest_4: i8,
    ) {
        Self::append_String16_ref(this, first);
        {
            rt::temp!(t_1, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), rest_3);
            Self::appendAll_i8_String16_i8(this, rest, t_1.live(), rest_4);
        }
    }

    #[inline]
    pub unsafe fn appendAll_String16_u16(this: *mut Self, first: *mut String16, rest: u16) {
        Self::append_String16_ref(this, first);
        Self::appendAll_u16(this, rest);
    }

    #[inline]
    pub unsafe fn appendAll_String16_i8(this: *mut Self, first: *mut String16, rest: i8) {
        Self::append_String16_ref(this, first);
        Self::appendAll_i8(this, rest);
    }

    #[inline]
    pub unsafe fn appendAll_String16_0cce(
        this: *mut Self,
        first: *mut String16,
        rest: *const i8,
        rest_3: *mut String16,
        rest_4: *const i8,
        rest_5: *mut String16,
    ) {
        Self::append_String16_ref(this, first);
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), rest_3);
            Self::appendAll_const_i8_ptr_0ae6(this, rest, t_1.live(), rest_4, {
                String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), rest_5);
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn appendAll_String16_const_i8_ptr_String16(
        this: *mut Self,
        first: *mut String16,
        rest: *const i8,
        rest_3: *mut String16,
    ) {
        Self::append_String16_ref(this, first);
        {
            rt::temp!(t_1, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), rest_3);
            Self::appendAll_const_i8_ptr_String16(this, rest, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn appendAll_String16_const_i8_ptr(this: *mut Self, first: *mut String16, rest: *const i8) {
        Self::append_String16_ref(this, first);
        Self::appendAll_const_i8_ptr(this, rest);
    }

    #[inline]
    pub unsafe fn appendAll_String16_String16_String16(
        this: *mut Self,
        first: *mut String16,
        rest: *mut String16,
        rest_3: *mut String16,
    ) {
        Self::append_String16_ref(this, first);
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), rest);
            Self::appendAll_String16_String16(this, t_1.live(), {
                String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), rest_3);
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn appendAll_String16_String16(this: *mut Self, first: *mut String16, rest: *mut String16) {
        Self::append_String16_ref(this, first);
        {
            rt::temp!(t_1, String16);
            String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), rest);
            Self::appendAll_String16(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn appendAll_String16(this: *mut Self, first: *mut String16) { Self::append_String16_ref(this, first); }
}

impl String16 {
    pub unsafe fn concat_i8_String16_i8(ret: *mut Self, args: i8, args_2: *mut Self, args_3: i8) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args_2);
            String16Builder::appendAll_i8_String16_i8(&raw mut builder, args, t_1.live(), args_3);
        }
        String16Builder::toString(ret, &raw mut builder);
    }

    pub unsafe fn concat_const_i8_ptr_String16_i8(ret: *mut Self, args: *const i8, args_2: *mut Self, args_3: i8) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args_2);
            String16Builder::appendAll_const_i8_ptr_String16_i8(&raw mut builder, args, t_1.live(), args_3);
        }
        String16Builder::toString(ret, &raw mut builder);
    }

    pub unsafe fn concat_const_i8_ptr_3238(ret: *mut Self, args: *const i8, args_2: *mut Self, args_3: *const i8) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args_2);
            String16Builder::appendAll_const_i8_ptr_718b(&raw mut builder, args, t_1.live(), args_3);
        }
        String16Builder::toString(ret, &raw mut builder);
    }

    pub unsafe fn concat_String16_i8_String16_i8(
        ret: *mut Self,
        args: *mut Self,
        args_2: i8,
        args_3: *mut Self,
        args_4: i8,
    ) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            rt::temp!(t_2, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args);
            String16Builder::appendAll_String16_i8_String16_i8(
                &raw mut builder,
                t_1.live(),
                args_2,
                {
                    Self::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), args_3);
                    t_2.live()
                },
                args_4,
            );
        }
        String16Builder::toString(ret, &raw mut builder);
    }

    pub unsafe fn concat_String16_u16(ret: *mut Self, args: *mut Self, args_2: u16) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args);
            String16Builder::appendAll_String16_u16(&raw mut builder, t_1.live(), args_2);
        }
        String16Builder::toString(ret, &raw mut builder);
    }

    pub unsafe fn concat_String16_ddb9(
        ret: *mut Self,
        args: *mut Self,
        args_2: *const i8,
        args_3: *mut Self,
        args_4: *const i8,
        args_5: *mut Self,
    ) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            rt::temp!(t_2, Self);
            rt::temp!(t_3, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args);
            String16Builder::appendAll_String16_0cce(
                &raw mut builder,
                t_1.live(),
                args_2,
                {
                    Self::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), args_3);
                    t_2.live()
                },
                args_4,
                {
                    Self::v8_inspector_ctor_String16_ref_58ce5(t_3.p(), args_5);
                    t_3.live()
                },
            );
        }
        String16Builder::toString(ret, &raw mut builder);
    }

    pub unsafe fn concat_String16_String16_String16(
        ret: *mut Self,
        args: *mut Self,
        args_2: *mut Self,
        args_3: *mut Self,
    ) {
        let mut builder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut builder);
        let _builder = rt::guard(&raw mut builder);
        {
            rt::temp!(t_1, Self);
            rt::temp!(t_2, Self);
            rt::temp!(t_3, Self);
            Self::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), args);
            String16Builder::appendAll_String16_String16_String16(
                &raw mut builder,
                t_1.live(),
                {
                    Self::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), args_2);
                    t_2.live()
                },
                {
                    Self::v8_inspector_ctor_String16_ref_58ce5(t_3.p(), args_3);
                    t_3.live()
                },
            );
        }
        String16Builder::toString(ret, &raw mut builder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_String16 {
    pub _empty: u8,
}

impl hash_String16 {
    #[inline]
    pub unsafe fn call(self, string: *const String16) -> usize { String16::hash(string) }
}
