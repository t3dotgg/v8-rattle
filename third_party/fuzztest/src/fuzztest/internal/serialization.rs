// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/serialization.cc, third_party/fuzztest/src/fuzztest/internal/serialization.h

use crate::imports::{SimpleAtod, StrAppend, StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref, StrCat};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::lib::__variant::monostate::monostate;
use crate::lib::array::array_i32_4;
use crate::lib::ctype::{isalnum, isprint, isspace};
use crate::lib::limits::numeric_limits_f64_max_digits10_;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_i32_ptr, __wrap_iter_const_u8_ptr,
};
use crate::src::copies::lib::__optional::optional::{
    optional_Flag, optional_array_u8_16, optional_bool, optional_f64, optional_string_view, optional_u16, optional_u32,
    optional_u8,
};
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::tuple::tuple_i32;
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__optional::optional::{
    optional_ElementOfImplCorpusType, optional_IRObject, optional_Span_const_IRObject, optional_array_i32_4,
    optional_i8, optional_tuple_i32, optional_tuple_i32_i32_vector_u8, optional_tuple_i32_i32_vector_u8_bool,
    optional_tuple_string, optional_tuple_string_string, optional_tuple_vector_i32_i32, optional_vector_i32,
    optional_vector_u16, optional_vector_u8,
};
use crate::test_::unittests::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_10, integral_constant_usize_11, integral_constant_usize_12, integral_constant_usize_13,
    integral_constant_usize_14, integral_constant_usize_15, integral_constant_usize_5, integral_constant_usize_6,
    integral_constant_usize_7, integral_constant_usize_8, integral_constant_usize_9,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_IRObject;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_131067, FormatSpecTemplate_655355_262148, FormatSpecTemplate_655355_262148_262148,
    FormatSpecTemplate_655355_654848,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::numbers::SimpleAtoi_usize;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StrAppendFormat_i32_const_i8_ptr, StrAppendFormat_i32_f64, StrAppendFormat_i32_i8_array_i8_array,
    StrAppendFormat_i8,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_IRObject;
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_i32_ref_Lambda_ref_tuple_i32_ref_1370_ccf40,
    __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_e80ac,
    __Cr_apply_Lambda_tuple_string_string_ref_Lambda_ref_tuple_string_string_ref_1370_b6cfc,
    __Cr_apply_Lambda_tuple_vector_i32_i32_ref_Lambda_ref_tuple_vector_i32_i32_ref_1370_50b8a, apply_Lambda_0c7a,
    apply_Lambda_2f8c, apply_Lambda_6167, apply_Lambda_79de, apply_Lambda_8dd1, apply_Lambda_array_i32_4_ref,
    apply_Lambda_array_u8_16_ref, apply_Lambda_b55c, apply_Lambda_e150, apply_Lambda_ef7b,
    apply_Lambda_tuple_optional_i32_ref, apply_Lambda_tuple_optional_string_ref, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_optional_i32, tuple_optional_i32_3e04, tuple_optional_i32_7fe4,
    tuple_optional_i32_85e9, tuple_optional_string, tuple_optional_string_optional_string, tuple_optional_u8_0002,
    tuple_optional_vector_i32_optional_i32, tuple_string, tuple_string_string, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    get_f64_monostate_555e, get_if_f64_monostate_ab77, get_if_string_monostate_92ff, get_if_usize_monostate_ab4b,
    get_if_vector_IRObject_648c, get_string_monostate_5b5a, get_usize_monostate_3a78, get_vector_IRObject_d9f3,
    holds_alternative_f64_monostate_3573, holds_alternative_monostate_a41c, holds_alternative_string_monostate_35a2,
    holds_alternative_usize_monostate_2952, holds_alternative_vector_IRObject_d0de, variant_monostate_usize_0d8c,
    visit_9895, visit_OutputVisitor_a8e4,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_16_Lambda_Lambda_54_3242e, internal_ApplyIndex_1_Lambda_Lambda_54_3a0f8,
    internal_ApplyIndex_1_Lambda_Lambda_54_4ff9b, internal_ApplyIndex_2_Lambda_Lambda_54_1f74a,
    internal_ApplyIndex_2_Lambda_Lambda_54_e6b62, internal_ApplyIndex_3_Lambda_Lambda_54_e0f84,
    internal_ApplyIndex_4_Lambda_Lambda_54_77423, internal_ApplyIndex_4_Lambda_Lambda_54_d0517,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputVisitor {
    pub indent: i32,
    pub out: *mut string,
}

impl OutputVisitor {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: usize) {
        {
            rt::large!(t_1, AlphaNum);
            StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref((*this).out, &AlphaNum::new(c"i: ".as_ptr()), {
                AlphaNum::ctor_usize(t_1, value);
                t_1
            });
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, value: f64) {
        // Print with the maximum precision necessary to prevent losses.
        StrAppendFormat_i32_f64(
            (*this).out,
            &FormatSpecTemplate_655355_654848::new(c"d: %.*g".as_ptr()),
            numeric_limits_f64_max_digits10_.p(),
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, value: *const string) {
        StrAppend((*this).out, &AlphaNum::new(c"s: \"".as_ptr()));
        for c in rt::values(string::begin_const(value).__i_, string::end_const(value).__i_) {
            if isprint(c as i32) != 0 && c != 92 && c as u8 != b'"' {
                string::append_usize_i8((*this).out, 1, c);
            } else {
                StrAppendFormat_i8((*this).out, &FormatSpecTemplate_131067::new(c"\\%03o".as_ptr()), &raw const c);
            }
        }
        StrAppend((*this).out, &AlphaNum::new(c"\"".as_ptr()));
    }

    #[inline]
    pub unsafe fn call_vector_IRObject_ref(this: *const Self, value: *const vector_IRObject) {
        for sub in rt::each(vector_IRObject::begin(value).__i_, vector_IRObject::end_const(value).__i_) {
            let has_subs = IRObject::HasSubs(sub);
            StrAppendFormat_i32_i8_array_i8_array(
                (*this).out,
                &FormatSpecTemplate_655355_262148_262148::new(c"%*ssub {%s".as_ptr()),
                &raw const (*this).indent,
                rt::EMPTY.as_ptr() as *const [i8; 1],
                if has_subs { c"\n".as_ptr() as *const [i8; 2] } else { c" ".as_ptr() as *const [i8; 2] },
            );
            IRObject::visit_OutputVisitor(sub, &mut Self { indent: (*this).indent.wrapping_add(2), out: (*this).out });
            StrAppendFormat_i32_const_i8_ptr(
                (*this).out,
                &FormatSpecTemplate_655355_262148::new(c"%*s}\n".as_ptr()),
                &if has_subs { (*this).indent } else { 0 },
                if has_subs { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
            );
        }
    }
}

pub static kHeader: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"FUZZTESTv1".as_ptr(), __size_: 10 });

pub unsafe fn ReadToken(in_: *mut string_view) -> string_view {
    while !(*in_).__Cr_empty_const_13357() && isspace(*(*in_).__Cr_op_index_usize_const_fff00(0) as i32) != 0 {
        string_view::__Cr_remove_prefix_usize_12681(in_, 1);
    }
    if (*in_).__Cr_empty_const_13357() {
        return *in_;
    }
    let mut end: usize = 1;
    let is_literal = ReadToken_Lambda { _empty: 0 };
    if ReadToken_Lambda::call(&raw const is_literal, *(*in_).__Cr_op_index_usize_const_fff00(0)) {
        while end < (*in_).__Cr_size_const_ed89c()
            && ReadToken_Lambda::call(&raw const is_literal, *(*in_).__Cr_op_index_usize_const_fff00(end))
        {
            end = end.wrapping_add(1);
        }
    } else if *(*in_).__Cr_op_index_usize_const_fff00(0) as u8 == b'"' {
        while end < (*in_).__Cr_size_const_ed89c() && *(*in_).__Cr_op_index_usize_const_fff00(end) as u8 != b'"' {
            end = end.wrapping_add(1);
        }
        if end < (*in_).__Cr_size_const_ed89c() {
            end = end.wrapping_add(1);
        }
    }
    let res: string_view = (*in_).__Cr_substr_usize_usize_const_620df(0, end);
    string_view::__Cr_remove_prefix_usize_12681(in_, end);
    res
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadToken_Lambda {
    pub _empty: u8,
}

impl ReadToken_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool {
        isalnum(c as i32) != 0 || c as u8 == b'+' || c as u8 == b'-' || c as u8 == b'.'
    }
}

pub unsafe fn ReadScalar_usize_ref(out: *mut usize, value: string_view) -> bool { SimpleAtoi_usize(value, out) }

pub unsafe fn ReadScalar(out: *mut f64, value: string_view) -> bool { SimpleAtod(value, out) }

pub unsafe fn ReadScalar_string_ref(out: *mut string, mut value: string_view) -> bool {
    if value.__Cr_empty_const_13357() || *value.__Cr_op_index_usize_const_fff00(0) as u8 != b'"' {
        return false;
    }
    string_view::__Cr_remove_prefix_usize_12681(&raw mut value, 1);
    if value.__Cr_empty_const_13357() || *value.back() as u8 != b'"' {
        return false;
    }
    string_view::remove_suffix(&raw mut value, 1);
    while !value.__Cr_empty_const_13357() {
        if *value.__Cr_op_index_usize_const_fff00(0) != 92 {
            string::op_add_assign(out, *value.__Cr_op_index_usize_const_fff00(0));
            string_view::__Cr_remove_prefix_usize_12681(&raw mut value, 1);
        } else {
            let mut v: u32 = 0;
            if value.__Cr_size_const_ed89c() < 4 {
                return false;
            }
            for i in 1..4i32 {
                if *value.__Cr_op_index_usize_const_fff00(i as usize) < b'0' as i8
                    || *value.__Cr_op_index_usize_const_fff00(i as usize) > b'7' as i8
                {
                    return false;
                }
                v = 8u32
                    .wrapping_mul(v)
                    .wrapping_add(*value.__Cr_op_index_usize_const_fff00(i as usize) as u32)
                    .wrapping_sub(b'0' as u32);
            }
            if v > 255 {
                return false;
            }
            string::op_add_assign(out, v as i8);
            string_view::__Cr_remove_prefix_usize_12681(&raw mut value, 4);
        }
    }
    true
}

pub const kMaxParseRecursionDepth: i32 = 128;

pub unsafe fn ParseImpl(obj: *mut IRObject, str_: *mut string_view, recursion_depth: i32) -> bool {
    if recursion_depth > kMaxParseRecursionDepth {
        return false;
    }
    let mut key = ReadToken(str_);
    if key.__Cr_empty_const_13357()
        || op_eq_i8_char_traits_i8_1(key, string_view { __data_: c"}".as_ptr(), __size_: 1 })
    {
        // The object is empty. Put the token back and return.
        *str_ = string_view::new_i8_ptr_usize(
            key.__Cr_data_const_6cc5d(),
            rt::ptr_diff(
                (*str_).__Cr_data_const_6cc5d().add((*str_).__Cr_size_const_ed89c()),
                key.__Cr_data_const_6cc5d(),
            ) as usize,
        );
        return true;
    }
    if op_eq_i8_char_traits_i8_1(key, string_view { __data_: c"sub".as_ptr(), __size_: 3 }) {
        let v: *mut vector_IRObject = IRObject::MutableSubs(obj);
        loop {
            if !op_eq_i8_char_traits_i8_1(ReadToken(str_), string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
                return false;
            }
            if !ParseImpl(vector_IRObject::emplace_back(v), str_, recursion_depth.wrapping_add(1)) {
                return false;
            }
            if !op_eq_i8_char_traits_i8_1(ReadToken(str_), string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
                return false;
            }
            key = ReadToken(str_);
            if !op_eq_i8_char_traits_i8_1(key, string_view { __data_: c"sub".as_ptr(), __size_: 3 }) {
                break;
            }
        }
        // We are done reading this repeated sub.
        // Put the token back for the caller.
        *str_ = string_view::new_i8_ptr_usize(
            key.__Cr_data_const_6cc5d(),
            rt::ptr_diff(
                (*str_).__Cr_data_const_6cc5d().add((*str_).__Cr_size_const_ed89c()),
                key.__Cr_data_const_6cc5d(),
            ) as usize,
        );
        true
    } else {
        if !op_eq_i8_char_traits_i8_1(ReadToken(str_), string_view { __data_: c":".as_ptr(), __size_: 1 }) {
            return false;
        }
        let value = ReadToken(str_);
        if op_eq_i8_char_traits_i8_1(key, string_view { __data_: c"i".as_ptr(), __size_: 1 }) {
            ReadScalar_usize_ref(IRObject::MutableScalar_usize(obj), value)
        } else if op_eq_i8_char_traits_i8_1(key, string_view { __data_: c"d".as_ptr(), __size_: 1 }) {
            ReadScalar(IRObject::MutableScalar_f64(obj), value)
        } else if op_eq_i8_char_traits_i8_1(key, string_view { __data_: c"s".as_ptr(), __size_: 1 }) {
            ReadScalar_string_ref(IRObject::MutableScalar_string(obj), value)
        } else {
            // Unrecognized key
            false
        }
    }
}

pub type BinaryFormatHeader = i8;
pub mod binary_format_header {
    pub const kEmpty: i8 = 0;
    pub const kUInt64: i8 = 1;
    pub const kDouble: i8 = 2;
    pub const kString: i8 = 3;
    pub const kObject: i8 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOutputVisitor {
    pub buf: *mut i8,
    pub offset: *mut usize,
}

impl BinaryOutputVisitor {
    #[inline]
    pub unsafe fn call_monostate(this: *const Self, p1: monostate) {
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = binary_format_header::kEmpty;
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: usize) {
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = binary_format_header::kUInt64;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(value);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<usize>());
    }

    #[inline]
    pub unsafe fn call(this: *const Self, value: f64) {
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = binary_format_header::kDouble;
            ((*this).buf.add(*(*this).offset).add(1) as *mut f64).write_unaligned(value);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<f64>());
    }

    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, value: *const string) {
        let size = string::size(value);
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = binary_format_header::kString;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(size);
            rt::memcpy(
                (*this).buf.add(*(*this).offset).add(1).add(size_of::<usize>()) as *mut rt::c_void,
                string::data_const(value) as *const rt::c_void,
                size,
            );
        }
        *(*this).offset = (*(*this).offset).wrapping_add((1 + size_of::<usize>()).wrapping_add(size));
    }

    #[inline]
    pub unsafe fn call_vector_IRObject_ref(this: *const Self, value: *const vector_IRObject) {
        let size = vector_IRObject::size(value);
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = binary_format_header::kObject;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(size);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<usize>());
        for sub in rt::each(vector_IRObject::begin(value).__i_, vector_IRObject::end_const(value).__i_) {
            IRObject::visit_BinaryOutputVisitor(sub, &mut Self { buf: (*this).buf, offset: (*this).offset });
        }
    }
}

pub static kBinaryHeader: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"FUZZTESTv1b".as_ptr(), __size_: 11 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryParseBuf {
    pub str_: *const i8,
    pub size: usize,
}

impl BinaryParseBuf {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn Advance(this: *mut Self, mut s: usize) {
        if s > (*this).size {
            s = (*this).size;
        }
        (*this).str_ = (*this).str_.add(s);
        (*this).size = (*this).size.wrapping_sub(s);
    }
}

pub unsafe fn BinaryParse(obj: *mut IRObject, buf: *mut BinaryParseBuf, recursion_depth: i32) -> bool {
    if recursion_depth > kMaxParseRecursionDepth {
        return false;
    }
    if (*buf).empty() {
        return false;
    }
    let h = *(*buf).str_.add(0);
    BinaryParseBuf::Advance(buf, 1);
    match h {
        binary_format_header::kEmpty => return true,
        binary_format_header::kUInt64 => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let t: *mut usize = IRObject::MutableScalar_usize(obj);
            *t = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::Advance(buf, size_of::<usize>());
            return true;
        }
        binary_format_header::kDouble => {
            if (*buf).size < size_of::<f64>() {
                return false;
            }
            let t: *mut f64 = IRObject::MutableScalar_f64(obj);
            *t = ((*buf).str_ as *const f64).read_unaligned();
            BinaryParseBuf::Advance(buf, size_of::<f64>());
            return true;
        }
        binary_format_header::kString => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let str_size: usize = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::Advance(buf, size_of::<usize>());
            if (*buf).size < str_size {
                return false;
            }
            {
                rt::temp!(t_1, string);
                string::ctor_i8_ptr(t_1.p(), (*buf).str_, str_size, rt::zeroed!(allocator_i8));
                let a_2 = t_1.live();
                string::__Cr_op_assign_string_ref_7549b(IRObject::MutableScalar_string(obj), a_2)
            };
            BinaryParseBuf::Advance(buf, str_size);
            return true;
        }
        binary_format_header::kObject => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let vec_size: usize = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::Advance(buf, size_of::<usize>());
            // This could happen for malformed inputs.
            if vec_size > (*buf).size {
                return false;
            }
            let v: *mut vector_IRObject = IRObject::MutableSubs(obj);
            vector_IRObject::reserve(v, vec_size);
            let mut i: usize = 0;
            while i < vec_size {
                if !BinaryParse(vector_IRObject::emplace_back(v), buf, recursion_depth.wrapping_add(1)) {
                    return false;
                }
                i = i.wrapping_add(1);
            }
            return true;
        }
        _ => {}
    }
    false
}

pub unsafe fn IsInBinaryFormat(str_: string_view) -> bool {
    // Not using absl::string_view or std::memcmp because they could be
    // instrumented and using them could pollute coverage.
    str_.__Cr_size_const_ed89c() >= 11
        && rt::memcmp(
            str_.__Cr_data_const_6cc5d() as *const rt::c_void,
            (*kBinaryHeader.p()).__Cr_data_const_6cc5d() as *const rt::c_void,
            11usize,
        ) == 0
}

pub unsafe fn SerializeIRObject(ret: *mut string, obj: *const IRObject, binary_format: bool) {
    if binary_format {
        let mut offset: usize = 11;
        // Determine the output size before writing to the output to avoid
        // reallocation.
        IRObject::visit_BinaryOutputVisitor(
            obj,
            &mut BinaryOutputVisitor { buf: std::ptr::null_mut::<i8>(), offset: &raw mut offset },
        );
        string::ctor(ret);
        let _out = rt::guard(ret);
        string::resize(ret, offset);
        rt::memcpy_inline(
            string::data(ret) as *mut rt::c_void,
            (*kBinaryHeader.p()).__Cr_data_const_6cc5d() as *const rt::c_void,
            11usize,
        );
        offset = 11;
        IRObject::visit_BinaryOutputVisitor(
            obj,
            &mut BinaryOutputVisitor { buf: string::data(ret), offset: &raw mut offset },
        );
        _out.forget();
        return;
    }
    StrCat(ret, &AlphaNum::new_string_view(*kHeader.p()), &AlphaNum::new(c"\n".as_ptr()));
    let _out_2 = rt::guard(ret);
    IRObject::visit_OutputVisitor(obj, &mut OutputVisitor { indent: 0, out: ret });
    _out_2.forget();
}

// TODO(lszekeres): Return StatusOr<IRObject>.
pub unsafe fn ParseIRObject(ret: *mut optional_IRObject, mut str_: string_view) {
    let mut object = IRObject::new();
    let _object = rt::guard(&raw mut object);
    if IsInBinaryFormat(str_) {
        let mut buf = BinaryParseBuf { str_: str_.__Cr_data_const_6cc5d(), size: str_.__Cr_size_const_ed89c() };
        BinaryParseBuf::Advance(&raw mut buf, 11);
        if !BinaryParse(&raw mut object, &raw mut buf, 0) || !buf.empty() {
            *ret = optional_IRObject::new(nullopt);
            return;
        }
    } else {
        if !op_eq_i8_char_traits_i8_1(ReadToken(&raw mut str_), *kHeader.p()) {
            *ret = optional_IRObject::new(nullopt);
            return;
        }
        if !ParseImpl(&raw mut object, &raw mut str_, 0) || !ReadToken(&raw mut str_).__Cr_empty_const_13357() {
            *ret = optional_IRObject::new(nullopt);
            return;
        }
    }
    optional_IRObject::ctor_IRObject_0(ret, &raw mut object);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject {
    pub value_: variant_monostate_usize_0d8c,
}

impl rt::Destroy for IRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut IRObject) { IRObject::dtor(this) }
}

impl IRObject {
    #[inline]
    pub unsafe fn no_adl_ctor_IRObject_ref_3de0c(this: *mut Self, p1: *const Self) {
        variant_monostate_usize_0d8c::__Cr_ctor_variant_monostate_usize_0d8c_ref_a4d4d(
            &raw mut (*this).value_,
            &raw const (*p1).value_,
        );
    }

    #[inline]
    pub unsafe fn no_adl_ctor_IRObject_ref_cf82d(this: *mut Self, p1: *mut Self) {
        variant_monostate_usize_0d8c::__Cr_ctor_variant_monostate_usize_0d8c_ref_5afe6(
            &raw mut (*this).value_,
            &raw mut (*p1).value_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_monostate_usize_0d8c::dtor(&raw mut (*this).value_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { value_: variant_monostate_usize_0d8c::new_monostate_0() } }

    #[inline]
    pub unsafe fn new_bool_0(v: bool) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_i8_0(v: i8) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_0(v: ElementOfImplCorpusType) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v) }
    }

    #[inline]
    pub unsafe fn new_i32_0(v: i32) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_u8_0(v: u8) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_u32_0(v: u32) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_usize_0(v: usize) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v) }
    }

    #[inline]
    pub unsafe fn new_u16_0(v: u16) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_Flag_0(v: Flag) -> Self {
        Self { value_: variant_monostate_usize_0d8c::new_usize_0_0_0_usize_1_0(v as usize) }
    }

    #[inline]
    pub unsafe fn new_f64_0(v: f64) -> Self { Self { value_: variant_monostate_usize_0d8c::new_f64_0_0_0_f64_2_0(v) } }

    #[inline]
    pub unsafe fn ctor_variant_monostate_usize_0d8c(this: *mut Self, v: *mut variant_monostate_usize_0d8c) {
        variant_monostate_usize_0d8c::__Cr_ctor_variant_monostate_usize_0d8c_ref_5afe6(&raw mut (*this).value_, v);
    }

    // Returns true if it has subs, false otherwise.
    #[inline]
    pub unsafe fn HasSubs(this: *const Self) -> bool {
        holds_alternative_vector_IRObject_d0de(&raw const (*this).value_)
    }

    // Accessors for scalars to simplify their use, and hide conversions when
    // needed.
    // Returns optional<T>, except when T is std::string it returns
    // std::optional<absl::string_view> to avoid a copy.
    #[inline]
    pub unsafe fn GetScalar_bool(this: *const Self) -> optional_bool {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() { optional_bool::new_bool_0(*i != 0) } else { optional_bool::new_nullopt_t(nullopt) }
    }

    #[inline]
    pub unsafe fn GetScalar_i8(this: *const Self) -> optional_i8 {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() { optional_i8::new_i8_0(*i as i8) } else { optional_i8::new_nullopt_t(nullopt) }
    }

    #[inline]
    pub unsafe fn GetScalar_f64(this: *const Self) -> optional_f64 {
        let i = get_if_f64_monostate_ab77(&raw const (*this).value_);
        if !i.is_null() { optional_f64::new_f64_0(*i) } else { optional_f64::new_nullopt_t(nullopt) }
    }

    #[inline]
    pub unsafe fn GetScalar_ElementOfImplCorpusType(this: *const Self) -> optional_ElementOfImplCorpusType {
        let mut inner = Self::GetScalar_usize(this);
        if inner.__Cr_to_bool_const_8ddb6() {
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(*optional_usize::__Cr_op_deref_ab5e7(
                &raw mut inner,
            ))
        } else {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        }
    }

    #[inline]
    pub unsafe fn GetScalar_i32(this: *const Self) -> optional_i32 {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() {
            optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(*i as i32)
        } else {
            optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
        }
    }

    #[inline]
    pub unsafe fn GetScalar_string(this: *const Self) -> optional_string_view {
        let mut out = optional_string_view::new();
        let s = get_if_string_monostate_92ff(&raw const (*this).value_);
        if !s.is_null() {
            optional_string_view::__Cr_op_assign_string_ref_0_string_ref_444_6b75f(&raw mut out, s);
        }
        out
    }

    #[inline]
    pub unsafe fn GetScalar_u8(this: *const Self) -> optional_u8 {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() { optional_u8::new_u8_0(*i as u8) } else { optional_u8::new_nullopt_t(nullopt) }
    }

    #[inline]
    pub unsafe fn GetScalar_u32(this: *const Self) -> optional_u32 {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() { optional_u32::new_u32_0(*i as u32) } else { optional_u32::new_nullopt_t(nullopt) }
    }

    #[inline]
    pub unsafe fn GetScalar_usize(this: *const Self) -> optional_usize {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() {
            optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(*i)
        } else {
            optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt)
        }
    }

    #[inline]
    pub unsafe fn GetScalar_u16(this: *const Self) -> optional_u16 {
        let i = get_if_usize_monostate_ab4b(&raw const (*this).value_);
        if !i.is_null() { optional_u16::new_u16_0(*i as u16) } else { optional_u16::new_nullopt_t(nullopt) }
    }

    #[inline]
    pub unsafe fn GetScalar_Flag(this: *const Self) -> optional_Flag {
        let mut inner = Self::GetScalar_i32(this);
        if inner.__Cr_to_bool_const_7d003() {
            optional_Flag::new_Flag_0(*optional_i32::__Cr_op_deref_ddeea(&raw mut inner))
        } else {
            optional_Flag::new_nullopt_t(nullopt)
        }
    }

    // Sets this node have the Scalar type T, and returns a mutable reference to
    // the value.
    #[inline]
    pub unsafe fn MutableScalar_f64(this: *mut Self) -> *mut f64 {
        if !holds_alternative_f64_monostate_3573(&raw const (*this).value_) {
            variant_monostate_usize_0d8c::emplace_f64_2_0(&raw mut (*this).value_);
        }
        get_f64_monostate_555e(&raw mut (*this).value_)
    }

    #[inline]
    pub unsafe fn MutableScalar_string(this: *mut Self) -> *mut string {
        if !holds_alternative_string_monostate_35a2(&raw const (*this).value_) {
            variant_monostate_usize_0d8c::emplace_string_3_0(&raw mut (*this).value_);
        }
        get_string_monostate_5b5a(&raw mut (*this).value_)
    }

    #[inline]
    pub unsafe fn MutableScalar_usize(this: *mut Self) -> *mut usize {
        if !holds_alternative_usize_monostate_2952(&raw const (*this).value_) {
            variant_monostate_usize_0d8c::emplace_usize_1_0(&raw mut (*this).value_);
        }
        get_usize_monostate_3a78(&raw mut (*this).value_)
    }

    // If this node contains subs, return it as a Span. Otherwise, nullopt.
    #[inline]
    pub unsafe fn Subs(this: *const Self) -> optional_Span_const_IRObject {
        let i = get_if_vector_IRObject_648c(&raw const (*this).value_);
        if !i.is_null() {
            return optional_Span_const_IRObject::new_vector_IRObject_ref_0(i);
        }
        // The empty vector is serialized the same way as the monostate: nothing.
        // Handle that case too.
        if holds_alternative_monostate_a41c(&raw const (*this).value_) {
            return optional_Span_const_IRObject::new_Span_const_IRObject_0(Span_const_IRObject::new());
        }
        optional_Span_const_IRObject::new(nullopt)
    }

    // Set this node to contain subs, and return a reference to the vector of
    // them.
    // Overwrites any existing data.
    #[inline]
    pub unsafe fn MutableSubs(this: *mut Self) -> *mut vector_IRObject {
        if !holds_alternative_vector_IRObject_d0de(&raw const (*this).value_) {
            variant_monostate_usize_0d8c::emplace_vector_IRObject_4_0(&raw mut (*this).value_);
        }
        get_vector_IRObject_d9f3(&raw mut (*this).value_)
    }

    // Conversion functions to map IRObject to/from corpus values.
    // Corpus types have restrictions.
    // They must be one of:
    //  - A scalar (integer, floating, string).
    //  - A dynamic container (eg std::vector), where the inner type is also
    //    supported.
    //  - A tuple-like, where the inner types are supported.
    //  - A std::variant, where the inner types are supported.
    //  - A monostate object.
    //  - A protobuf message object.
    //  - An IRObject itself.
    #[inline]
    pub unsafe fn FromCorpus_bool(ret: *mut Self, value: bool) { *ret = Self::new_bool_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_i8(ret: *mut Self, value: i8) { *ret = Self::new_i8_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_f64(ret: *mut Self, value: f64) { *ret = Self::new_f64_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_ElementOfImplCorpusType(ret: *mut Self, value: ElementOfImplCorpusType) {
        *ret = Self::new_ElementOfImplCorpusType_0(value);
    }

    #[inline]
    pub unsafe fn FromCorpus_i32(ret: *mut Self, value: i32) { *ret = Self::new_i32_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_array_i32_4(ret: *mut Self, value: *const array_i32_4) {
        // Must be a tuple like object.
        apply_Lambda_array_i32_4_ref(ret, &mut IRObject_FromCorpus_array_i32_4_Lambda { _empty: 0 }, value);
    }

    #[inline]
    pub unsafe fn FromCorpus_array_u8_16(ret: *mut Self, value: *const array_u8_16) {
        // Must be a tuple like object.
        apply_Lambda_array_u8_16_ref(ret, &mut IRObject_FromCorpus_array_u8_16_Lambda { _empty: 0 }, value);
    }

    #[inline]
    pub unsafe fn FromCorpus_string(ret: *mut Self, value: *const string) {
        {
            rt::temp!(t_1, variant_monostate_usize_0d8c);
            variant_monostate_usize_0d8c::ctor_string_ref_0_0_0_string_3_0(t_1.p(), value);
            Self::ctor_variant_monostate_usize_0d8c(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn FromCorpus_tuple_i32_i32_vector_u8_bool(ret: *mut Self, value: *const tuple_i32_i32_vector_u8_bool) {
        // Must be a tuple like object.
        apply_Lambda_b55c(ret, &mut IRObject_FromCorpus_tuple_i32_i32_vector_u8_bool_Lambda { _empty: 0 }, value);
    }

    #[inline]
    pub unsafe fn FromCorpus_tuple_i32_i32_vector_u8(ret: *mut Self, value: *const tuple_i32_i32_vector_u8) {
        // Must be a tuple like object.
        apply_Lambda_e150(ret, &mut IRObject_FromCorpus_tuple_i32_i32_vector_u8_Lambda { _empty: 0 }, value);
    }

    #[inline]
    pub unsafe fn FromCorpus_tuple_i32(ret: *mut Self, value: *const tuple_i32) {
        // Must be a tuple like object.
        __Cr_apply_Lambda_tuple_i32_ref_Lambda_ref_tuple_i32_ref_1370_ccf40(
            ret,
            &mut IRObject_FromCorpus_tuple_i32_Lambda { _empty: 0 },
            value,
        );
    }

    #[inline]
    pub unsafe fn FromCorpus_tuple_string_string(ret: *mut Self, value: *const tuple_string_string) {
        // Must be a tuple like object.
        __Cr_apply_Lambda_tuple_string_string_ref_Lambda_ref_tuple_string_string_ref_1370_b6cfc(
            ret,
            &mut IRObject_FromCorpus_tuple_string_string_Lambda { _empty: 0 },
            value,
        );
    }

    #[inline]
    pub unsafe fn FromCorpus_tuple_string(ret: *mut Self, value: *const tuple_string) {
        // Must be a tuple like object.
        __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_e80ac(
            ret,
            &mut IRObject_FromCorpus_tuple_string_Lambda { _empty: 0 },
            value,
        );
    }

    #[inline]
    pub unsafe fn FromCorpus_tuple_vector_i32_i32(ret: *mut Self, value: *const tuple_vector_i32_i32) {
        // Must be a tuple like object.
        __Cr_apply_Lambda_tuple_vector_i32_i32_ref_Lambda_ref_tuple_vector_i32_i32_ref_1370_50b8a(
            ret,
            &mut IRObject_FromCorpus_tuple_vector_i32_i32_Lambda { _empty: 0 },
            value,
        );
    }

    #[inline]
    pub unsafe fn FromCorpus_vector_i32(ret: *mut Self, value: *const vector_i32) {
        *ret = Self::new();
        let _obj = rt::guard(ret);
        let v: *mut vector_IRObject = Self::MutableSubs(ret);
        vector_IRObject::reserve(v, vector_i32::size(value));
        for elem in rt::each(vector_i32::begin_const(value).__i_, vector_i32::end_const(value).__i_) {
            {
                rt::temp!(t_1, Self);
                Self::FromCorpus_i32(t_1.p(), *elem);
                vector_IRObject::push_back(v, t_1.live());
            }
        }
        _obj.forget();
    }

    #[inline]
    pub unsafe fn FromCorpus_vector_u8(ret: *mut Self, value: *const vector_u8) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, variant_monostate_usize_0d8c);
            variant_monostate_usize_0d8c::ctor_string_0_0_0_string_3_0(t_1.p(), {
                string::ctor_i8_ptr(
                    t_2.p(),
                    vector_u8::data_const(value) as *const i8,
                    vector_u8::size(value),
                    rt::zeroed!(allocator_i8),
                );
                t_2.live()
            });
            Self::ctor_variant_monostate_usize_0d8c(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn FromCorpus_vector_u16(ret: *mut Self, value: *const __Cr_vector_u16_afb8d) {
        *ret = Self::new();
        let _obj = rt::guard(ret);
        let v: *mut vector_IRObject = Self::MutableSubs(ret);
        vector_IRObject::reserve(v, __Cr_vector_u16_afb8d::size(value));
        for elem in
            rt::each(__Cr_vector_u16_afb8d::begin_const(value).__i_, __Cr_vector_u16_afb8d::end_const(value).__i_)
        {
            {
                rt::temp!(t_1, Self);
                Self::FromCorpus_u16(t_1.p(), *elem);
                vector_IRObject::push_back(v, t_1.live());
            }
        }
        _obj.forget();
    }

    #[inline]
    pub unsafe fn FromCorpus_u8(ret: *mut Self, value: u8) { *ret = Self::new_u8_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_u32(ret: *mut Self, value: u32) { *ret = Self::new_u32_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_usize(ret: *mut Self, value: usize) { *ret = Self::new_usize_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_u16(ret: *mut Self, value: u16) { *ret = Self::new_u16_0(value); }

    #[inline]
    pub unsafe fn FromCorpus_Flag(ret: *mut Self, value: Flag) { *ret = Self::new_Flag_0(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_tuple_i32_i32_vector_u8_bool_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_tuple_string_string_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_array_i32_4_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_tuple_vector_i32_i32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_tuple_i32_i32_vector_u8_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_tuple_i32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_array_u8_16_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_FromCorpus_tuple_string_Lambda {
    pub _empty: u8,
}

impl IRObject_FromCorpus_array_i32_4_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32_i32_i32(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const i32,
        elem_4: *const i32,
    ) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 4);
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            IRObject::FromCorpus_i32(t_1.p(), *elem);
            vector_IRObject::push_back(v, t_1.live());
            IRObject::FromCorpus_i32(t_2.p(), *elem_2);
            vector_IRObject::push_back(v, t_2.live());
            IRObject::FromCorpus_i32(t_3.p(), *elem_3);
            vector_IRObject::push_back(v, t_3.live());
            IRObject::FromCorpus_i32(t_4.p(), *elem_4);
            vector_IRObject::push_back(v, t_4.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_array_u8_16_Lambda {
    #[inline]
    pub unsafe fn call_u8_u8_u8_u8_u8_91e4(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const u8,
        elem_2: *const u8,
        elem_3: *const u8,
        elem_4: *const u8,
        elem_5: *const u8,
        elem_6: *const u8,
        elem_7: *const u8,
        elem_8: *const u8,
        elem_9: *const u8,
        elem_10: *const u8,
        elem_11: *const u8,
        elem_12: *const u8,
        elem_13: *const u8,
        elem_14: *const u8,
        elem_15: *const u8,
        elem_16: *const u8,
    ) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 16);
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_8, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_10, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_12, IRObject);
            rt::temp!(t_13, IRObject);
            rt::temp!(t_14, IRObject);
            rt::temp!(t_15, IRObject);
            rt::temp!(t_16, IRObject);
            IRObject::FromCorpus_u8(t_1.p(), *elem);
            vector_IRObject::push_back(v, t_1.live());
            IRObject::FromCorpus_u8(t_2.p(), *elem_2);
            vector_IRObject::push_back(v, t_2.live());
            IRObject::FromCorpus_u8(t_3.p(), *elem_3);
            vector_IRObject::push_back(v, t_3.live());
            IRObject::FromCorpus_u8(t_4.p(), *elem_4);
            vector_IRObject::push_back(v, t_4.live());
            IRObject::FromCorpus_u8(t_5.p(), *elem_5);
            vector_IRObject::push_back(v, t_5.live());
            IRObject::FromCorpus_u8(t_6.p(), *elem_6);
            vector_IRObject::push_back(v, t_6.live());
            IRObject::FromCorpus_u8(t_7.p(), *elem_7);
            vector_IRObject::push_back(v, t_7.live());
            IRObject::FromCorpus_u8(t_8.p(), *elem_8);
            vector_IRObject::push_back(v, t_8.live());
            IRObject::FromCorpus_u8(t_9.p(), *elem_9);
            vector_IRObject::push_back(v, t_9.live());
            IRObject::FromCorpus_u8(t_10.p(), *elem_10);
            vector_IRObject::push_back(v, t_10.live());
            IRObject::FromCorpus_u8(t_11.p(), *elem_11);
            vector_IRObject::push_back(v, t_11.live());
            IRObject::FromCorpus_u8(t_12.p(), *elem_12);
            vector_IRObject::push_back(v, t_12.live());
            IRObject::FromCorpus_u8(t_13.p(), *elem_13);
            vector_IRObject::push_back(v, t_13.live());
            IRObject::FromCorpus_u8(t_14.p(), *elem_14);
            vector_IRObject::push_back(v, t_14.live());
            IRObject::FromCorpus_u8(t_15.p(), *elem_15);
            vector_IRObject::push_back(v, t_15.live());
            IRObject::FromCorpus_u8(t_16.p(), *elem_16);
            vector_IRObject::push_back(v, t_16.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_tuple_i32_i32_vector_u8_bool_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32_vector_u8_bool(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const vector_u8,
        elem_4: *const bool,
    ) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 4);
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            IRObject::FromCorpus_i32(t_1.p(), *elem);
            vector_IRObject::push_back(v, t_1.live());
            IRObject::FromCorpus_i32(t_2.p(), *elem_2);
            vector_IRObject::push_back(v, t_2.live());
            IRObject::FromCorpus_vector_u8(t_3.p(), elem_3);
            vector_IRObject::push_back(v, t_3.live());
            IRObject::FromCorpus_bool(t_4.p(), *elem_4);
            vector_IRObject::push_back(v, t_4.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_tuple_i32_i32_vector_u8_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32_vector_u8(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const vector_u8,
    ) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 3);
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            IRObject::FromCorpus_i32(t_1.p(), *elem);
            vector_IRObject::push_back(v, t_1.live());
            IRObject::FromCorpus_i32(t_2.p(), *elem_2);
            vector_IRObject::push_back(v, t_2.live());
            IRObject::FromCorpus_vector_u8(t_3.p(), elem_3);
            vector_IRObject::push_back(v, t_3.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_tuple_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32(ret: *mut IRObject, this: *const Self, elem: *const i32) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 1);
        {
            rt::temp!(t_1, IRObject);
            IRObject::FromCorpus_i32(t_1.p(), *elem);
            vector_IRObject::push_back(v, t_1.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_tuple_string_string_Lambda {
    #[inline]
    pub unsafe fn call_string_string(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const string,
        elem_2: *const string,
    ) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 2);
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            IRObject::FromCorpus_string(t_1.p(), elem);
            vector_IRObject::push_back(v, t_1.live());
            IRObject::FromCorpus_string(t_2.p(), elem_2);
            vector_IRObject::push_back(v, t_2.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_tuple_string_Lambda {
    #[inline]
    pub unsafe fn call_string(ret: *mut IRObject, this: *const Self, elem: *const string) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 1);
        {
            rt::temp!(t_1, IRObject);
            IRObject::FromCorpus_string(t_1.p(), elem);
            vector_IRObject::push_back(v, t_1.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject_FromCorpus_tuple_vector_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_vector_i32_i32(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const vector_i32,
        elem_2: *const i32,
    ) {
        let mut obj = IRObject::new();
        let _obj = rt::guard(&raw mut obj);
        let v: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
        vector_IRObject::reserve(v, 2);
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            IRObject::FromCorpus_vector_i32(t_1.p(), elem);
            vector_IRObject::push_back(v, t_1.live());
            IRObject::FromCorpus_i32(t_2.p(), *elem_2);
            vector_IRObject::push_back(v, t_2.live());
        }
        IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
    }
}

impl IRObject {
    #[inline]
    pub unsafe fn ToCorpus_bool(this: *const Self) -> optional_bool {
        let mut v = Self::GetScalar_bool(this);
        if v.to_bool() {
            return optional_bool::new_bool_0(*optional_bool::__Cr_op_deref_978b4(&raw mut v));
        }
        optional_bool::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_i8(this: *const Self) -> optional_i8 {
        let mut v = Self::GetScalar_i8(this);
        if v.to_bool() {
            return optional_i8::new_i8_0(*optional_i8::__Cr_op_deref_8fbf7(&raw mut v));
        }
        optional_i8::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_f64(this: *const Self) -> optional_f64 {
        let mut v = Self::GetScalar_f64(this);
        if v.to_bool() {
            return optional_f64::new_f64_0(*optional_f64::__Cr_op_deref_d173e(&raw mut v));
        }
        optional_f64::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_ElementOfImplCorpusType(this: *const Self) -> optional_ElementOfImplCorpusType {
        let mut v = Self::GetScalar_ElementOfImplCorpusType(this);
        if v.to_bool() {
            return optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut v),
            );
        }
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_i32(this: *const Self) -> optional_i32 {
        let mut v = Self::GetScalar_i32(this);
        if v.__Cr_to_bool_const_7d003() {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(*optional_i32::__Cr_op_deref_ddeea(&raw mut v));
        }
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_array_i32_4(this: *const Self) -> optional_array_i32_4 {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 4
        {
            return optional_array_i32_4::new(nullopt);
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts =
            internal_ApplyIndex_4_Lambda_Lambda_54_d0517(IRObject_ToCorpus_array_i32_4_Lambda_311 { it: &raw mut it });
        apply_Lambda_8dd1(&mut IRObject_ToCorpus_array_i32_4_Lambda_315 { _empty: 0 }, &raw mut parts)
    }

    #[inline]
    pub unsafe fn ToCorpus_array_u8_16(this: *const Self) -> optional_array_u8_16 {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 16
        {
            return optional_array_u8_16::new_nullopt_t(nullopt);
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts =
            internal_ApplyIndex_16_Lambda_Lambda_54_3242e(IRObject_ToCorpus_array_u8_16_Lambda_311 { it: &raw mut it });
        apply_Lambda_6167(&mut IRObject_ToCorpus_array_u8_16_Lambda_315 { _empty: 0 }, &raw mut parts)
    }

    #[inline]
    pub unsafe fn ToCorpus_string(ret: *mut optional_string, this: *const Self) {
        let mut v = Self::GetScalar_string(this);
        if optional_string_view::to_bool(&raw const v) {
            {
                rt::temp!(t_1, string);
                string::ctor_string_view_0(
                    t_1.p(),
                    *optional_string_view::op_deref(&raw mut v),
                    rt::zeroed!(allocator_i8),
                );
                optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, t_1.live());
            }
            return;
        }
        *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
    }

    #[inline]
    pub unsafe fn ToCorpus_tuple_i32_i32_vector_u8_bool(
        ret: *mut optional_tuple_i32_i32_vector_u8_bool,
        this: *const Self,
    ) {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 4
        {
            *ret = optional_tuple_i32_i32_vector_u8_bool::new(nullopt);
            return;
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts = rt::room!(tuple_optional_i32_3e04);
        internal_ApplyIndex_4_Lambda_Lambda_54_77423(
            &raw mut parts,
            IRObject_ToCorpus_tuple_i32_i32_vector_u8_bool_Lambda_311 { it: &raw mut it },
        );
        let _parts = rt::guard(&raw mut parts);
        apply_Lambda_ef7b(
            ret,
            &mut IRObject_ToCorpus_tuple_i32_i32_vector_u8_bool_Lambda_315 { _empty: 0 },
            &raw mut parts,
        );
    }

    #[inline]
    pub unsafe fn ToCorpus_tuple_i32_i32_vector_u8(ret: *mut optional_tuple_i32_i32_vector_u8, this: *const Self) {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 3
        {
            *ret = optional_tuple_i32_i32_vector_u8::new(nullopt);
            return;
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts = rt::room!(tuple_optional_i32_85e9);
        internal_ApplyIndex_3_Lambda_Lambda_54_e0f84(
            &raw mut parts,
            IRObject_ToCorpus_tuple_i32_i32_vector_u8_Lambda_311 { it: &raw mut it },
        );
        let _parts = rt::guard(&raw mut parts);
        apply_Lambda_2f8c(ret, &mut IRObject_ToCorpus_tuple_i32_i32_vector_u8_Lambda_315 { _empty: 0 }, &raw mut parts);
    }

    #[inline]
    pub unsafe fn ToCorpus_tuple_i32(this: *const Self) -> optional_tuple_i32 {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 1
        {
            return optional_tuple_i32::new(nullopt);
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts =
            internal_ApplyIndex_1_Lambda_Lambda_54_4ff9b(IRObject_ToCorpus_tuple_i32_Lambda_311 { it: &raw mut it });
        apply_Lambda_tuple_optional_i32_ref(&mut IRObject_ToCorpus_tuple_i32_Lambda_315 { _empty: 0 }, &raw mut parts)
    }

    #[inline]
    pub unsafe fn ToCorpus_tuple_string_string(ret: *mut optional_tuple_string_string, this: *const Self) {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 2
        {
            *ret = optional_tuple_string_string::new(nullopt);
            return;
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts = rt::room!(tuple_optional_string_optional_string);
        internal_ApplyIndex_2_Lambda_Lambda_54_1f74a(
            &raw mut parts,
            IRObject_ToCorpus_tuple_string_string_Lambda_311 { it: &raw mut it },
        );
        let _parts = rt::guard(&raw mut parts);
        apply_Lambda_79de(ret, &mut IRObject_ToCorpus_tuple_string_string_Lambda_315 { _empty: 0 }, &raw mut parts);
    }

    #[inline]
    pub unsafe fn ToCorpus_tuple_string(ret: *mut optional_tuple_string, this: *const Self) {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 1
        {
            *ret = optional_tuple_string::new(nullopt);
            return;
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts = rt::room!(tuple_optional_string);
        internal_ApplyIndex_1_Lambda_Lambda_54_3a0f8(
            &raw mut parts,
            IRObject_ToCorpus_tuple_string_Lambda_311 { it: &raw mut it },
        );
        let _parts = rt::guard(&raw mut parts);
        apply_Lambda_tuple_optional_string_ref(
            ret,
            &mut IRObject_ToCorpus_tuple_string_Lambda_315 { _empty: 0 },
            &raw mut parts,
        );
    }

    #[inline]
    pub unsafe fn ToCorpus_tuple_vector_i32_i32(ret: *mut optional_tuple_vector_i32_i32, this: *const Self) {
        // Must be a tuple like object.
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems)
            || (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).size() != 2
        {
            *ret = optional_tuple_vector_i32_i32::new(nullopt);
            return;
        }
        let mut it: *const Self = (*optional_Span_const_IRObject::op_arrow(&raw mut elems)).begin();
        let mut parts = rt::room!(tuple_optional_vector_i32_optional_i32);
        internal_ApplyIndex_2_Lambda_Lambda_54_e6b62(
            &raw mut parts,
            IRObject_ToCorpus_tuple_vector_i32_i32_Lambda_311 { it: &raw mut it },
        );
        let _parts = rt::guard(&raw mut parts);
        apply_Lambda_0c7a(ret, &mut IRObject_ToCorpus_tuple_vector_i32_i32_Lambda_315 { _empty: 0 }, &raw mut parts);
    }

    #[inline]
    pub unsafe fn ToCorpus_vector_i32(ret: *mut optional_vector_i32, this: *const Self) {
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems) {
            *ret = optional_vector_i32::new_nullopt_t(nullopt);
            return;
        }
        let mut out = vector_i32::new();
        let _out = rt::guard(&raw mut out);
        let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut elems);
        for elem in rt::each((*range_1).begin(), (*range_1).end()) {
            let mut inner = Self::ToCorpus_i32(elem);
            if inner.__Cr_to_bool_const_7d003() {
                vector_i32::__Cr_insert___wrap_iter_const_i32_ptr_i32_ref_b5ef1(
                    &raw mut out,
                    __wrap_iter_const_i32_ptr::new_i32_ptr_0(vector_i32::end(&raw mut out)),
                    optional_i32::__Cr_op_deref_dcf9f(&raw mut inner),
                );
            } else {
                *ret = optional_vector_i32::new_nullopt_t(nullopt);
                return;
            }
        }
        *ret = optional_vector_i32::new_vector_i32_0(&raw mut out);
    }

    #[inline]
    pub unsafe fn ToCorpus_vector_u8(ret: *mut optional_vector_u8, this: *const Self) {
        let v = get_if_string_monostate_92ff(&raw const (*this).value_);
        if !v.is_null() {
            let mut out = vector_u8::new();
            let _out = rt::guard(&raw mut out);
            vector_u8::resize(&raw mut out, string::size(v));
            if !string::empty(v) {
                rt::memcpy(
                    vector_u8::data(&raw mut out) as *mut rt::c_void,
                    string::data_const(v) as *const rt::c_void,
                    string::size(v),
                );
            }
            *ret = optional_vector_u8::new_vector_u8_0(&raw mut out);
            return;
        }
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems) {
            *ret = optional_vector_u8::new_nullopt_t(nullopt);
            return;
        }
        let mut out = vector_u8::new();
        let _out_2 = rt::guard(&raw mut out);
        let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut elems);
        for elem in rt::each((*range_1).begin(), (*range_1).end()) {
            let mut inner = Self::ToCorpus_u8(elem);
            if inner.to_bool() {
                vector_u8::__Cr_insert___wrap_iter_const_u8_ptr_u8_ref_9acf3(
                    &raw mut out,
                    __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut out)),
                    optional_u8::__Cr_op_deref_b3c8a(&raw mut inner),
                );
            } else {
                *ret = optional_vector_u8::new_nullopt_t(nullopt);
                return;
            }
        }
        *ret = optional_vector_u8::new_vector_u8_0(&raw mut out);
    }

    #[inline]
    pub unsafe fn ToCorpus_vector_u16(ret: *mut optional_vector_u16, this: *const Self) {
        let mut elems = Self::Subs(this);
        if !optional_Span_const_IRObject::to_bool(&raw const elems) {
            *ret = optional_vector_u16::new(nullopt);
            return;
        }
        let mut out = __Cr_vector_u16_afb8d::new();
        let _out = rt::guard(&raw mut out);
        let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut elems);
        for elem in rt::each((*range_1).begin(), (*range_1).end()) {
            let mut inner = Self::ToCorpus_u16(elem);
            if inner.to_bool() {
                __Cr_vector_u16_afb8d::__Cr_insert___wrap_iter_const_u16_ptr_u16_ref_77c0e(
                    &raw mut out,
                    __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(__Cr_vector_u16_afb8d::end(&raw mut out)),
                    optional_u16::__Cr_op_deref_acc79(&raw mut inner),
                );
            } else {
                *ret = optional_vector_u16::new(nullopt);
                return;
            }
        }
        *ret = optional_vector_u16::new_vector_u16_0(&raw mut out);
    }

    #[inline]
    pub unsafe fn ToCorpus_u8(this: *const Self) -> optional_u8 {
        let mut v = Self::GetScalar_u8(this);
        if v.to_bool() {
            return optional_u8::new_u8_0(*optional_u8::__Cr_op_deref_3a985(&raw mut v));
        }
        optional_u8::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_u32(this: *const Self) -> optional_u32 {
        let mut v = Self::GetScalar_u32(this);
        if v.to_bool() {
            return optional_u32::new_u32_0(*optional_u32::__Cr_op_deref_7b1ba(&raw mut v));
        }
        optional_u32::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_usize(this: *const Self) -> optional_usize {
        let mut v = Self::GetScalar_usize(this);
        if v.__Cr_to_bool_const_8ddb6() {
            return optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(*optional_usize::__Cr_op_deref_ab5e7(
                &raw mut v,
            ));
        }
        optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_u16(this: *const Self) -> optional_u16 {
        let mut v = Self::GetScalar_u16(this);
        if v.to_bool() {
            return optional_u16::new_u16_0(*optional_u16::__Cr_op_deref_0606a(&raw mut v));
        }
        optional_u16::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn ToCorpus_Flag(this: *const Self) -> optional_Flag {
        let mut v = Self::GetScalar_Flag(this);
        if v.to_bool() {
            return optional_Flag::new_Flag_0(*optional_Flag::__Cr_op_deref_71c9e(&raw mut v));
        }
        optional_Flag::new_nullopt_t(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_array_i32_4_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_vector_i32_i32_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_string_string_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_string_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_array_u8_16_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_i32_i32_vector_u8_bool_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_i32_Lambda_311 {
    pub it: *mut *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_i32_i32_vector_u8_Lambda_311 {
    pub it: *mut *const IRObject,
}

impl IRObject_ToCorpus_array_u8_16_Lambda_311 {
    #[inline]
    pub unsafe fn call_deb4(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
        I_6: integral_constant_usize_5,
        I_7: integral_constant_usize_6,
        I_8: integral_constant_usize_7,
        I_9: integral_constant_usize_8,
        I_10: integral_constant_usize_9,
        I_11: integral_constant_usize_10,
        I_12: integral_constant_usize_11,
        I_13: integral_constant_usize_12,
        I_14: integral_constant_usize_13,
        I_15: integral_constant_usize_14,
        I_16: integral_constant_usize_15,
    ) -> tuple_optional_u8_0002 {
        let v_1 = *(*this).it;
        *(*this).it = v_1.add(1);
        tuple_optional_u8_0002::new_optional_u8_90ae(
            IRObject::ToCorpus_u8(v_1),
            IRObject::ToCorpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::ToCorpus_u8({
                let v_3 = *(*this).it;
                *(*this).it = v_3.add(1);
                v_3
            }),
            IRObject::ToCorpus_u8({
                let v_4 = *(*this).it;
                *(*this).it = v_4.add(1);
                v_4
            }),
            IRObject::ToCorpus_u8({
                let v_5 = *(*this).it;
                *(*this).it = v_5.add(1);
                v_5
            }),
            IRObject::ToCorpus_u8({
                let v_6 = *(*this).it;
                *(*this).it = v_6.add(1);
                v_6
            }),
            IRObject::ToCorpus_u8({
                let v_7 = *(*this).it;
                *(*this).it = v_7.add(1);
                v_7
            }),
            IRObject::ToCorpus_u8({
                let v_8 = *(*this).it;
                *(*this).it = v_8.add(1);
                v_8
            }),
            IRObject::ToCorpus_u8({
                let v_9 = *(*this).it;
                *(*this).it = v_9.add(1);
                v_9
            }),
            IRObject::ToCorpus_u8({
                let v_10 = *(*this).it;
                *(*this).it = v_10.add(1);
                v_10
            }),
            IRObject::ToCorpus_u8({
                let v_11 = *(*this).it;
                *(*this).it = v_11.add(1);
                v_11
            }),
            IRObject::ToCorpus_u8({
                let v_12 = *(*this).it;
                *(*this).it = v_12.add(1);
                v_12
            }),
            IRObject::ToCorpus_u8({
                let v_13 = *(*this).it;
                *(*this).it = v_13.add(1);
                v_13
            }),
            IRObject::ToCorpus_u8({
                let v_14 = *(*this).it;
                *(*this).it = v_14.add(1);
                v_14
            }),
            IRObject::ToCorpus_u8({
                let v_15 = *(*this).it;
                *(*this).it = v_15.add(1);
                v_15
            }),
            IRObject::ToCorpus_u8({
                let v_16 = *(*this).it;
                *(*this).it = v_16.add(1);
                v_16
            }),
        )
    }
}

impl IRObject_ToCorpus_tuple_i32_i32_vector_u8_bool_Lambda_311 {
    #[inline]
    pub unsafe fn call_91c2(
        ret: *mut tuple_optional_i32_3e04,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_3, optional_vector_u8);
            let v_1 = *(*this).it;
            *(*this).it = v_1.add(1);
            tuple_optional_i32_3e04::ctor_optional_i32_19e3(
                ret,
                IRObject::ToCorpus_i32(v_1),
                IRObject::ToCorpus_i32({
                    let v_2 = *(*this).it;
                    *(*this).it = v_2.add(1);
                    v_2
                }),
                {
                    IRObject::ToCorpus_vector_u8(t_3.p(), {
                        let v_4 = *(*this).it;
                        *(*this).it = v_4.add(1);
                        v_4
                    });
                    t_3.live()
                },
                &mut IRObject::ToCorpus_bool({
                    let v_5 = *(*this).it;
                    *(*this).it = v_5.add(1);
                    v_5
                }),
            );
        }
    }
}

impl IRObject_ToCorpus_array_i32_4_Lambda_311 {
    #[inline]
    pub unsafe fn call_a8ff(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) -> tuple_optional_i32_7fe4 {
        let v_1 = *(*this).it;
        *(*this).it = v_1.add(1);
        tuple_optional_i32_7fe4::new_optional_i32_f09a(
            IRObject::ToCorpus_i32(v_1),
            IRObject::ToCorpus_i32({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::ToCorpus_i32({
                let v_3 = *(*this).it;
                *(*this).it = v_3.add(1);
                v_3
            }),
            IRObject::ToCorpus_i32({
                let v_4 = *(*this).it;
                *(*this).it = v_4.add(1);
                v_4
            }),
        )
    }
}

impl IRObject_ToCorpus_tuple_i32_i32_vector_u8_Lambda_311 {
    #[inline]
    pub unsafe fn call_ce5b(
        ret: *mut tuple_optional_i32_85e9,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_3, optional_vector_u8);
            let v_1 = *(*this).it;
            *(*this).it = v_1.add(1);
            tuple_optional_i32_85e9::ctor_optional_i32_ea56(
                ret,
                IRObject::ToCorpus_i32(v_1),
                IRObject::ToCorpus_i32({
                    let v_2 = *(*this).it;
                    *(*this).it = v_2.add(1);
                    v_2
                }),
                {
                    IRObject::ToCorpus_vector_u8(t_3.p(), {
                        let v_4 = *(*this).it;
                        *(*this).it = v_4.add(1);
                        v_4
                    });
                    t_3.live()
                },
            );
        }
    }
}

impl IRObject_ToCorpus_tuple_vector_i32_i32_Lambda_311 {
    #[inline]
    pub unsafe fn call_bad2(
        ret: *mut tuple_optional_vector_i32_optional_i32,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_vector_i32);
            IRObject::ToCorpus_vector_i32(t_1.p(), {
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            });
            tuple_optional_vector_i32_optional_i32::ctor_68f3(
                ret,
                t_1.live(),
                &mut IRObject::ToCorpus_i32({
                    let v_3 = *(*this).it;
                    *(*this).it = v_3.add(1);
                    v_3
                }),
            );
        }
    }
}

impl IRObject_ToCorpus_tuple_string_string_Lambda_311 {
    #[inline]
    pub unsafe fn call_50a9(
        ret: *mut tuple_optional_string_optional_string,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_3, optional_string);
            IRObject::ToCorpus_string(t_1.p(), {
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            });
            tuple_optional_string_optional_string::ctor_optional_string_8f5d(ret, t_1.live(), {
                IRObject::ToCorpus_string(t_3.p(), {
                    let v_4 = *(*this).it;
                    *(*this).it = v_4.add(1);
                    v_4
                });
                t_3.live()
            });
        }
    }
}

impl IRObject_ToCorpus_tuple_string_Lambda_311 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut tuple_optional_string,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_string);
            IRObject::ToCorpus_string(t_1.p(), {
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            });
            tuple_optional_string::ctor_optional_string_0(ret, t_1.live());
        }
    }
}

impl IRObject_ToCorpus_tuple_i32_Lambda_311 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> tuple_optional_i32 {
        let v_1 = *(*this).it;
        *(*this).it = v_1.add(1);
        tuple_optional_i32::new_optional_i32_0(IRObject::ToCorpus_i32(v_1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_array_u8_16_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_i32_i32_vector_u8_bool_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_string_string_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_array_i32_4_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_vector_i32_i32_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_string_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_i32_i32_vector_u8_Lambda_315 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject_ToCorpus_tuple_i32_Lambda_315 {
    pub _empty: u8,
}

impl IRObject_ToCorpus_array_i32_4_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_i32_07a4(
        this: *const Self,
        part: *mut optional_i32,
        part_2: *mut optional_i32,
        part_3: *mut optional_i32,
        part_4: *mut optional_i32,
    ) -> optional_array_i32_4 {
        if !(*part).__Cr_to_bool_const_7d003()
            || (!(*part_2).__Cr_to_bool_const_7d003()
                || (!(*part_3).__Cr_to_bool_const_7d003() || !(*part_4).__Cr_to_bool_const_7d003()))
        {
            return optional_array_i32_4::new(nullopt);
        }
        optional_array_i32_4::new_array_i32_4_0(array_i32_4 {
            __elems_: [
                *optional_i32::__Cr_op_deref_dcf9f(part),
                *optional_i32::__Cr_op_deref_dcf9f(part_2),
                *optional_i32::__Cr_op_deref_dcf9f(part_3),
                *optional_i32::__Cr_op_deref_dcf9f(part_4),
            ],
        })
    }
}

impl IRObject_ToCorpus_tuple_i32_i32_vector_u8_bool_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_i32_bff8(
        ret: *mut optional_tuple_i32_i32_vector_u8_bool,
        this: *const Self,
        part: *mut optional_i32,
        part_2: *mut optional_i32,
        part_3: *mut optional_vector_u8,
        part_4: *mut optional_bool,
    ) {
        if !(*part).__Cr_to_bool_const_7d003()
            || (!(*part_2).__Cr_to_bool_const_7d003() || (!optional_vector_u8::to_bool(part_3) || !(*part_4).to_bool()))
        {
            *ret = optional_tuple_i32_i32_vector_u8_bool::new(nullopt);
            return;
        }
        *ret = {
            optional_tuple_i32_i32_vector_u8_bool::new_tuple_i32_i32_vector_u8_bool_0(
                &mut rt::scoped(tuple_i32_i32_vector_u8_bool::new_i32_i32_vector_u8_bool_0(
                    *optional_i32::__Cr_op_deref_dcf9f(part),
                    *optional_i32::__Cr_op_deref_dcf9f(part_2),
                    optional_vector_u8::__Cr_op_deref_f9840(part_3),
                    optional_bool::__Cr_op_deref_5be19(part_4),
                ))
                .0,
            )
        };
    }
}

impl IRObject_ToCorpus_tuple_i32_i32_vector_u8_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_i32_542a(
        ret: *mut optional_tuple_i32_i32_vector_u8,
        this: *const Self,
        part: *mut optional_i32,
        part_2: *mut optional_i32,
        part_3: *mut optional_vector_u8,
    ) {
        if !(*part).__Cr_to_bool_const_7d003()
            || (!(*part_2).__Cr_to_bool_const_7d003() || !optional_vector_u8::to_bool(part_3))
        {
            *ret = optional_tuple_i32_i32_vector_u8::new(nullopt);
            return;
        }
        *ret = {
            optional_tuple_i32_i32_vector_u8::new_tuple_i32_i32_vector_u8_0(
                &mut rt::scoped(tuple_i32_i32_vector_u8::new_i32_i32_vector_u8_0(
                    *optional_i32::__Cr_op_deref_dcf9f(part),
                    *optional_i32::__Cr_op_deref_dcf9f(part_2),
                    optional_vector_u8::__Cr_op_deref_f9840(part_3),
                ))
                .0,
            )
        };
    }
}

impl IRObject_ToCorpus_tuple_i32_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_i32(this: *const Self, part: *mut optional_i32) -> optional_tuple_i32 {
        if !(*part).__Cr_to_bool_const_7d003() {
            return optional_tuple_i32::new(nullopt);
        }
        optional_tuple_i32::new_tuple_i32_0(tuple_i32::new_i32_0(*optional_i32::__Cr_op_deref_dcf9f(part)))
    }
}

impl IRObject_ToCorpus_tuple_string_string_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_string_optional_string(
        ret: *mut optional_tuple_string_string,
        this: *const Self,
        part: *mut optional_string,
        part_2: *mut optional_string,
    ) {
        if !optional_string::__Cr_to_bool_const_a2d0d(part) || !optional_string::__Cr_to_bool_const_a2d0d(part_2) {
            *ret = optional_tuple_string_string::new(nullopt);
            return;
        }
        {
            rt::temp!(t_1, tuple_string_string);
            tuple_string_string::ctor_string_string_0(
                t_1.p(),
                optional_string::__Cr_op_deref_8257c(part),
                optional_string::__Cr_op_deref_8257c(part_2),
            );
            optional_tuple_string_string::ctor_tuple_string_string_0(ret, t_1.live());
        }
    }
}

impl IRObject_ToCorpus_tuple_string_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_string(ret: *mut optional_tuple_string, this: *const Self, part: *mut optional_string) {
        if !optional_string::__Cr_to_bool_const_a2d0d(part) {
            *ret = optional_tuple_string::new(nullopt);
            return;
        }
        {
            rt::temp!(t_1, tuple_string);
            tuple_string::ctor_string_0(t_1.p(), optional_string::__Cr_op_deref_8257c(part));
            optional_tuple_string::ctor_tuple_string_0(ret, t_1.live());
        }
    }
}

impl IRObject_ToCorpus_tuple_vector_i32_i32_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_vector_i32_optional_i32(
        ret: *mut optional_tuple_vector_i32_i32,
        this: *const Self,
        part: *mut optional_vector_i32,
        part_2: *mut optional_i32,
    ) {
        if !optional_vector_i32::to_bool(part) || !(*part_2).__Cr_to_bool_const_7d003() {
            *ret = optional_tuple_vector_i32_i32::new(nullopt);
            return;
        }
        *ret = {
            optional_tuple_vector_i32_i32::new_tuple_vector_i32_i32_0(
                &mut rt::scoped(tuple_vector_i32_i32::new_vector_i32_i32_0(
                    optional_vector_i32::__Cr_op_deref_2af73(part),
                    optional_i32::__Cr_op_deref_dcf9f(part_2),
                ))
                .0,
            )
        };
    }
}

impl IRObject_ToCorpus_array_u8_16_Lambda_315 {
    #[inline]
    pub unsafe fn call_optional_u8_af65(
        this: *const Self,
        part: *mut optional_u8,
        part_2: *mut optional_u8,
        part_3: *mut optional_u8,
        part_4: *mut optional_u8,
        part_5: *mut optional_u8,
        part_6: *mut optional_u8,
        part_7: *mut optional_u8,
        part_8: *mut optional_u8,
        part_9: *mut optional_u8,
        part_10: *mut optional_u8,
        part_11: *mut optional_u8,
        part_12: *mut optional_u8,
        part_13: *mut optional_u8,
        part_14: *mut optional_u8,
        part_15: *mut optional_u8,
        part_16: *mut optional_u8,
    ) -> optional_array_u8_16 {
        if !(*part).to_bool()
            || (!(*part_2).to_bool()
                || (!(*part_3).to_bool()
                    || (!(*part_4).to_bool()
                        || (!(*part_5).to_bool()
                            || (!(*part_6).to_bool()
                                || (!(*part_7).to_bool()
                                    || (!(*part_8).to_bool()
                                        || (!(*part_9).to_bool()
                                            || (!(*part_10).to_bool()
                                                || (!(*part_11).to_bool()
                                                    || (!(*part_12).to_bool()
                                                        || (!(*part_13).to_bool()
                                                            || (!(*part_14).to_bool()
                                                                || (!(*part_15).to_bool()
                                                                    || !(*part_16).to_bool()))))))))))))))
        {
            return optional_array_u8_16::new_nullopt_t(nullopt);
        }
        optional_array_u8_16::new_array_u8_16_0(array_u8_16 {
            __elems_: [
                *optional_u8::__Cr_op_deref_b3c8a(part),
                *optional_u8::__Cr_op_deref_b3c8a(part_2),
                *optional_u8::__Cr_op_deref_b3c8a(part_3),
                *optional_u8::__Cr_op_deref_b3c8a(part_4),
                *optional_u8::__Cr_op_deref_b3c8a(part_5),
                *optional_u8::__Cr_op_deref_b3c8a(part_6),
                *optional_u8::__Cr_op_deref_b3c8a(part_7),
                *optional_u8::__Cr_op_deref_b3c8a(part_8),
                *optional_u8::__Cr_op_deref_b3c8a(part_9),
                *optional_u8::__Cr_op_deref_b3c8a(part_10),
                *optional_u8::__Cr_op_deref_b3c8a(part_11),
                *optional_u8::__Cr_op_deref_b3c8a(part_12),
                *optional_u8::__Cr_op_deref_b3c8a(part_13),
                *optional_u8::__Cr_op_deref_b3c8a(part_14),
                *optional_u8::__Cr_op_deref_b3c8a(part_15),
                *optional_u8::__Cr_op_deref_b3c8a(part_16),
            ],
        })
    }
}

impl IRObject {
    #[inline]
    pub unsafe fn visit_BinaryOutputVisitor(this: *const Self, visitor: *mut BinaryOutputVisitor) {
        visit_9895(visitor, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn visit_OutputVisitor(this: *const Self, visitor: *mut OutputVisitor) {
        visit_OutputVisitor_a8e4(visitor, &raw const (*this).value_);
    }
}
