// Copyright 2023 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/status/internal/status_internal.cc, third_party/abseil-cpp/absl/status/internal/status_internal.h

use crate::imports::{
    CHexEscape, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum,
    absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7,
    absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b9791, to_string,
};
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, __atomic_base_i32_1, atomic_i32};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_acquire, memory_order_relaxed};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::{
    make_unique_Payloads_0, make_unique_Payloads_Payloads_ref_0, op_eq_Payloads_default_delete_Payloads,
    unique_ptr_Payloads,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_Cord, optional_string, optional_usize};
use crate::lib::__utility::swap::swap_const_Payloads_ptr;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::debugging::leak_check::IgnoreLeak_string;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_99a9d;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::{Cord, op_ne};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::{AlphaNum, StrAppend};
use crate::lib::third_party::abseil_cpp::absl::types::optional_ref::optional_ref_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::lib::third_party::abseil_cpp::absl::types::span::{MakeSpan_247b, Span_const_SourceLocation};
use crate::third_party::abseil_cpp::absl::container::inlined_vector::{InlinedVector_SourceLocation_1, Payloads};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashImpl_i32, Hash_i32};
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, StatusCodeToString, StatusToStringMode, op_and, status_code, status_to_string_mode,
};
use crate::third_party::abseil_cpp::absl::status::status_payload_printer::GetStatusPayloadPrinter;

impl StatusRep {
    pub unsafe fn Unref(this: *const Self) {
        // Fast path: if ref==1, there is no need for a RefCountDec (since
        // this is the only reference and therefore no other thread is
        // allowed to be mucking with r).
        if __atomic_base_i32_0::load(&raw const (*(this as *mut Self)).ref_.base.base, memory_order_acquire) == 1
            || __atomic_base_i32_1::fetch_sub(&raw mut (*(this as *mut Self)).ref_.base, 1, memory_order_acq_rel)
                .wrapping_sub(1)
                == 0
        {
            if !(this as *mut Self).is_null() {
                Self::dtor(this as *mut Self);
                rt::operator_delete(this as *mut rt::c_void);
            }
        }
    }
}

pub unsafe fn FindPayloadIndexByUrl(payloads: *const Payloads, type_url: string_view) -> optional_usize {
    if payloads.is_null() {
        return optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
    }
    let mut i: usize = 0;
    while i < Payloads::size(payloads) {
        if op_eq_i8_char_traits_i8_1(
            type_url,
            string::to_string_view(&raw const (*Payloads::op_index_const(payloads, i)).type_url),
        ) {
            return optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(i);
        }
        i = i.wrapping_add(1);
    }
    optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt)
}

impl StatusRep {
    pub unsafe fn GetPayload(ret: *mut optional_Cord, this: *const Self, type_url: string_view) {
        let mut index = FindPayloadIndexByUrl((*this).payloads_.get(), type_url);
        if index.base.base.base.base.base.__Cr_has_value_const_914d6() {
            optional_Cord::ctor_Cord_ref_0(
                ret,
                &raw mut (*Payloads::op_index(
                    (*this).payloads_.op_deref_Payloads_ptr_0(),
                    *optional_usize::value(&raw mut index),
                ))
                .payload,
            );
            return;
        }
        *ret = optional_Cord::new(nullopt);
    }

    pub unsafe fn SetPayload(this: *mut Self, type_url: string_view, payload: *mut Cord) {
        if op_eq_Payloads_default_delete_Payloads((*this).payloads_, std::ptr::null_mut::<rt::c_void>()) {
            unique_ptr_Payloads::op_assign(&raw mut (*this).payloads_, &mut rt::scoped(make_unique_Payloads_0()).0);
        }
        let mut index = FindPayloadIndexByUrl((*this).payloads_.get(), type_url);
        if index.base.base.base.base.base.__Cr_has_value_const_914d6() {
            Cord::op_assign(
                &raw mut (*Payloads::op_index(
                    (*this).payloads_.op_deref_Payloads_ptr_0(),
                    *optional_usize::value(&raw mut index),
                ))
                .payload,
                payload,
            );
            return;
        }
        {
            rt::temp!(t_1, Payload);
            Payloads::push_back((*this).payloads_.op_arrow(), {
                let v_2 = t_1.p();
                string::ctor_string_view_0(&raw mut (*v_2).type_url, type_url, rt::zeroed!(allocator_i8));
                (*v_2).payload = Cord::new(payload);
                t_1.live()
            });
        }
    }

    pub unsafe fn ErasePayload(this: *mut Self, type_url: string_view) -> StatusRep_EraseResult {
        let mut index = FindPayloadIndexByUrl((*this).payloads_.get(), type_url);
        if !index.base.base.base.base.base.__Cr_has_value_const_914d6() {
            return StatusRep_EraseResult { erased: false, new_rep: Status::PointerToRep(this) };
        }
        Payloads::erase(
            (*this).payloads_.op_arrow(),
            Payloads::begin((*this).payloads_.op_arrow()).add(*optional_usize::value(&raw mut index)),
        );
        if Payloads::empty((*this).payloads_.op_arrow())
            && string::empty(&raw const (*this).message_)
            && (*this).code_ != status_code::kOk
        {
            // Special case: If this can be represented inlined, it MUST be inlined
            // (== depends on this behavior). An out-of-line StatusRep with
            // StatusCode::kOk originates from Status::MakeNonOkStatusWithOkCode and
            // must stay out-of-line so it does not become OkStatus().
            let result = StatusRep_EraseResult { erased: true, new_rep: Status::CodeToInlinedRep((*this).code_) };
            Self::Unref(this);
            return result;
        }
        StatusRep_EraseResult { erased: true, new_rep: Status::PointerToRep(this) }
    }

    pub unsafe fn ForEachPayload(this: *const Self, visitor: absl_FunctionRef_fn_99a9d) {
        let payloads: *mut Payloads = (*this).payloads_.get();
        if !payloads.is_null() {
            let in_reverse: bool = Payloads::size(payloads) > 1 && payloads as usize % 13 > 6;
            let mut index: usize = 0;
            while index < Payloads::size(payloads) {
                let elem: *const Payload = Payloads::op_index(
                    payloads,
                    if in_reverse { Payloads::size(payloads).wrapping_sub(1).wrapping_sub(index) } else { index },
                );
                visitor.call(string::to_string_view(&raw const (*elem).type_url), &raw const (*elem).payload);
                index = index.wrapping_add(1);
            }
        }
    }

    pub unsafe fn GetSourceLocations(this: *const Self) -> Span_const_SourceLocation {
        MakeSpan_247b(&raw const (*this).source_locations_)
    }

    pub unsafe fn AddSourceLocation(this: *mut Self, loc: SourceLocation) {
        InlinedVector_SourceLocation_1::push_back(&raw mut (*this).source_locations_, &raw const loc);
    }

    pub unsafe fn ToString(ret: *mut string, this: *const Self, mode: StatusToStringMode) {
        string::ctor(ret);
        let _text = rt::guard(ret);
        {
            rt::temp!(t_1, string);
            StatusCodeToString(t_1.p(), Self::code(this));
            absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                ret,
                &AlphaNum::new_allocator_i8(t_1.live()),
                &AlphaNum::new(c": ".as_ptr()),
                &AlphaNum::new_allocator_i8(Self::message(this)),
            );
        }
        let with_payload: bool =
            op_and(mode, status_to_string_mode::kWithPayload) == status_to_string_mode::kWithPayload;
        if with_payload {
            let mut printer = GetStatusPayloadPrinter();
            Self::ForEachPayload(
                this,
                absl_FunctionRef_fn_99a9d::absl_new_Lambda_void_Lambda_ref_111_15257(&mut StatusRep_ToString_Lambda {
                    printer: &raw mut printer,
                    text: ret,
                }),
            );
        }
        let with_source_location: bool =
            op_and(mode, status_to_string_mode::kWithSourceLocation) == status_to_string_mode::kWithSourceLocation;
        if with_source_location && !InlinedVector_SourceLocation_1::empty(&raw const (*this).source_locations_) {
            let whitespace = string_view::__Cr_new_i8_ptr_1bb49(
                if (*(&mut Hash_i32 { _empty: 0 } as *mut Hash_i32 as *const HashImpl_i32)).call(42) % 2 == 0 {
                    rt::EMPTY.as_ptr()
                } else {
                    c" ".as_ptr()
                },
            );
            absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                ret,
                &AlphaNum::new(c"\n=== Source Location Trace: ===".as_ptr()),
                &AlphaNum::new_string_view(whitespace),
                &AlphaNum::new(c"\n".as_ptr()),
            );
            let range_1 = Self::GetSourceLocations(this);
            for loc in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::large!(t_2, AlphaNum);
                    absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b9791(
                        ret,
                        &AlphaNum::new(loc.file_name()),
                        &AlphaNum::new(c":".as_ptr()),
                        {
                            AlphaNum::ctor_u32(t_2, loc.line());
                            t_2
                        },
                        &AlphaNum::new(c"\n".as_ptr()),
                    );
                }
            }
        }
        _text.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep_ToString_Lambda {
    pub printer: *mut Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
    pub text: *mut string,
}

impl StatusRep_ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: string_view, payload: *const Cord) {
        let mut result = optional_string::__Cr_new_8fc27();
        let _result = rt::guard(&raw mut result);
        if (*(*this).printer).is_some() {
            {
                rt::temp!(t_1, optional_string);
                rt::known(*(*this).printer)(t_1.p(), type_url, payload);
                optional_string::__Cr_op_assign_optional_string_ref_da719(&raw mut result, t_1.live())
            };
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            StrAppend(
                (*this).text,
                &AlphaNum::new(c" [".as_ptr()),
                &AlphaNum::new_string_view(type_url),
                &AlphaNum::new(c"='".as_ptr()),
                &AlphaNum::new_allocator_i8({
                    if __optional_storage_base_string::__Cr_has_value_const_df46b(
                        &raw const result.base.base.base.base.base,
                    ) {
                        string::__Cr_ctor_string_ref_366d5(
                            t_2.p(),
                            optional_string::__Cr_op_deref_925f3(&raw mut result),
                        );
                    } else {
                        CHexEscape(
                            t_2.p(),
                            string::to_string_view({
                                to_string(t_3.p(), payload);
                                t_3.live()
                            }),
                        );
                    }
                    t_2.live()
                }),
                &AlphaNum::new(c"']".as_ptr()),
            );
        }
    }
}

impl StatusRep {
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).code_ != (*other).code_ {
            return false;
        }
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*this).message_, &raw const (*other).message_) {
            return false;
        }
        let this_payloads = (*this).payloads_.get() as *const Payloads;
        let other_payloads = (*other).payloads_.get() as *const Payloads;
        let mut no_payloads = Payloads::new();
        let _no_payloads = rt::guard(&raw mut no_payloads);
        let mut larger_payloads: *const Payloads =
            if !this_payloads.is_null() { this_payloads } else { &raw const no_payloads };
        let mut smaller_payloads: *const Payloads =
            if !other_payloads.is_null() { other_payloads } else { &raw const no_payloads };
        if Payloads::size(larger_payloads) < Payloads::size(smaller_payloads) {
            swap_const_Payloads_ptr(&raw mut larger_payloads, &raw mut smaller_payloads);
        }
        if Payloads::size(larger_payloads).wrapping_sub(Payloads::size(smaller_payloads)) > 1 {
            return false;
        }
        // Payloads can be ordered differently, so we can't just compare payload
        // vectors.
        let range_1: *const Payloads = larger_payloads;
        for payload in rt::each(Payloads::begin_const(range_1), Payloads::end(range_1)) {
            let mut found: bool = false;
            let range_2: *const Payloads = smaller_payloads;
            for other_payload in rt::each(Payloads::begin_const(range_2), Payloads::end(range_2)) {
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const (*payload).type_url,
                    &raw const (*other_payload).type_url,
                ) {
                    if op_ne(&raw const (*payload).payload, &raw const (*other_payload).payload) {
                        return false;
                    }
                    found = true;
                    break;
                }
            }
            if !found {
                return false;
            }
        }
        true
    }

    pub unsafe fn Clone_(
        this: *const Self,
        new_message: optional_ref_string_view,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> *mut Self {
        // Optimization: no need to create a clone if we already have a refcount of 1.
        if __atomic_base_i32_0::load(&raw const (*(this as *mut Self)).ref_.base.base, memory_order_acquire) == 1
            && !new_message.has_value()
            && include_payloads
            && include_source_locations
        {
            // All StatusRep instances are heap allocated and mutable, therefore this
            // const_cast will never cast away const from a stack instance.
            //
            // CloneAndUnref is the only method that doesn't involve an external cast to
            // get a mutable StatusRep* from the uintptr_t rep stored in Status.
            return this as *mut Self;
        }
        let mut payloads = unique_ptr_Payloads::new_default_delete_Payloads_0();
        let _payloads = rt::guard(&raw mut payloads);
        if include_payloads && (*this).payloads_.to_bool() {
            unique_ptr_Payloads::op_assign(
                &raw mut payloads,
                &mut rt::scoped(make_unique_Payloads_Payloads_ref_0((*this).payloads_.op_deref_Payloads_ptr_0())).0,
            );
        }
        let new_rep: *mut Self = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            new_rep,
            (*this).code_,
            optional_ref_string_view::value_or_string_ref(&raw const new_message, &raw const (*this).message_),
            unique_ptr_Payloads::new(&raw mut payloads),
        );
        if include_source_locations {
            InlinedVector_SourceLocation_1::op_assign(
                &raw mut (*new_rep).source_locations_,
                &raw const (*this).source_locations_,
            );
        }
        new_rep
    }

    pub unsafe fn CloneAndUnref(this: *const Self) -> *mut Self {
        Self::CloneAndUnref_optional_ref_string_view(this, optional_ref_string_view::new(nullopt), true, true)
    }

    pub unsafe fn CloneAndUnref_optional_ref_string_view(
        this: *const Self,
        new_message: optional_ref_string_view,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> *mut Self {
        let new_rep = Self::Clone_(this, new_message, include_payloads, include_source_locations);
        if new_rep as *const Self != this {
            Self::Unref(this);
        }
        new_rep
    }
}

// Convert canonical code to a value known to this binary.
pub unsafe fn MapToLocalCode(value: i32) -> StatusCode {
    let code = value;
    match code {
        status_code::kOk
        | status_code::kCancelled
        | status_code::kUnknown
        | status_code::kInvalidArgument
        | status_code::kDeadlineExceeded
        | status_code::kNotFound
        | status_code::kAlreadyExists
        | status_code::kPermissionDenied
        | status_code::kResourceExhausted
        | status_code::kFailedPrecondition
        | status_code::kAborted
        | status_code::kOutOfRange
        | status_code::kUnimplemented
        | status_code::kInternal
        | status_code::kUnavailable
        | status_code::kDataLoss
        | status_code::kUnauthenticated => code,
        _ => status_code::kUnknown,
    }
}

pub unsafe fn MakeCheckFailString(status: *const Status, prefix: *const i8) -> *const i8 {
    // There's no need to free this string since the process is crashing.
    {
        rt::temp!(t_2, string);
        let p_1 = rt::operator_new(size_of::<string>()) as *mut string;
        let t_3: AlphaNum = AlphaNum::new(prefix);
        let t_4: AlphaNum = AlphaNum::new(c" (".as_ptr());
        Status::ToString(t_2.p(), status, status_to_string_mode::kWithEverything);
        let t_5: AlphaNum = AlphaNum::new_allocator_i8(t_2.live());
        let t_6: AlphaNum = AlphaNum::new(c")".as_ptr());
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
            p_1,
            &raw const t_3,
            &raw const t_4,
            &raw const t_5,
            &raw const t_6,
        );
        string::c_str(IgnoreLeak_string(p_1))
    }
}

// Container for status payloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload {
    pub type_url: string,
    pub payload: Cord,
}

impl rt::Destroy for Payload {
    #[inline(always)]
    unsafe fn destroy(this: *mut Payload) { Payload::dtor(this) }
}

impl Payload {
    #[inline]
    pub unsafe fn status_internal_ctor_Payload_ref_12126(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_url, &raw const (*p1).type_url);
        Cord::ctor(&raw mut (*this).payload, &raw const (*p1).payload);
    }

    #[inline]
    pub unsafe fn status_internal_ctor_Payload_ref_34e7c(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_url, &raw mut (*p1).type_url);
        (*this).payload = Cord::new(&raw mut (*p1).payload);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).type_url, &raw mut (*p1).type_url);
        Cord::op_assign(&raw mut (*this).payload, &raw mut (*p1).payload);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Cord::dtor(&raw mut (*this).payload);
        string::dtor(&raw mut (*this).type_url);
    }
}

// Reference-counted representation of Status data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep {
    pub ref_: atomic_i32,
    pub code_: StatusCode,
    // As an internal implementation detail, we guarantee that if status.message()
    // is non-empty, then the resulting string_view is null terminated.
    // This is required to implement 'StatusMessageAsCStr(...)'
    //
    // NOTE: if most statuses are constructed with messages that are either empty
    // or so long they don't fit in the std::string's local storage (small string
    // optimization), replacing std::string with an entirely heap-allocated
    // string might save memory at scale.
    pub message_: string,
    pub source_locations_: InlinedVector_SourceLocation_1,
    pub payloads_: unique_ptr_Payloads,
}

impl StatusRep {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Payloads::dtor(&raw mut (*this).payloads_);
        InlinedVector_SourceLocation_1::dtor(&raw mut (*this).source_locations_);
        string::dtor(&raw mut (*this).message_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        code_arg: StatusCode,
        message_arg: string_view,
        mut payloads_arg: unique_ptr_Payloads,
    ) {
        let _payloads_arg = rt::guard(&raw mut payloads_arg);
        (*this).ref_ = atomic_i32::new_i32(1);
        (*this).code_ = code_arg;
        string::ctor_string_view_0(&raw mut (*this).message_, message_arg, rt::zeroed!(allocator_i8));
        (*this).source_locations_ = InlinedVector_SourceLocation_1::new();
        (*this).payloads_ = unique_ptr_Payloads::new(&raw mut payloads_arg);
    }

    #[inline]
    pub unsafe fn ctor_string_void(
        this: *mut Self,
        code_arg: StatusCode,
        message_arg: *mut string,
        mut payloads_arg: unique_ptr_Payloads,
    ) {
        let _payloads_arg = rt::guard(&raw mut payloads_arg);
        (*this).ref_ = atomic_i32::new_i32(1);
        (*this).code_ = code_arg;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).message_, message_arg);
        (*this).source_locations_ = InlinedVector_SourceLocation_1::new();
        (*this).payloads_ = unique_ptr_Payloads::new(&raw mut payloads_arg);
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> StatusCode { (*this).code_ }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const string { &raw const (*this).message_ }

    // Ref and unref are const to allow access through a const pointer, and are
    // used during copying operations.
    #[inline]
    pub unsafe fn Ref(this: *const Self) {
        __atomic_base_i32_1::fetch_add(&raw mut (*(this as *mut Self)).ref_.base, 1, memory_order_relaxed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep_EraseResult {
    pub erased: bool,
    pub new_rep: usize,
}
