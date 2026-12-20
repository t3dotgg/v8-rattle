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
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_acquire, memory_order_relaxed};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    default_delete_Payloads, make_unique_Payloads_0, make_unique_T_712, op_eq, unique_ptr_Payloads,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_Cord_0, __optional_storage_base_string,
    optional_string,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::debugging::leak_check::IgnoreLeak_string;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_99a9d;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::{Cord, op_ne};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::{AlphaNum, StrAppend};
use crate::lib::third_party::abseil_cpp::absl::types::optional_ref::optional_ref_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::lib::third_party::abseil_cpp::absl::types::span::{MakeSpan_247b, Span};
use crate::third_party::abseil_cpp::absl::container::inlined_vector::{InlinedVector, InlinedVector_SourceLocation_1};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, StatusCodeToString, StatusToStringMode, op_and, status_code, status_to_string_mode,
};
use crate::third_party::abseil_cpp::absl::status::status_payload_printer::GetStatusPayloadPrinter;

impl StatusRep {
    pub unsafe fn Unref(this: *const Self) {
        // Fast path: if ref==1, there is no need for a RefCountDec (since
        // this is the only reference and therefore no other thread is
        // allowed to be mucking with r).
        if <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(this as *mut Self)).ref_.base.base,
            memory_order_acquire,
        ) == 1
            || __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
                &raw mut (*(this as *mut Self)).ref_.base,
                1,
                memory_order_acq_rel,
            )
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

pub unsafe fn FindPayloadIndexByUrl(
    payloads: *const InlinedVector<Payload, 1>,
    type_url: basic_string_view<i8, char_traits_i8>,
) -> __Cr_optional_15d95<usize> {
    if payloads.is_null() {
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    let mut i: usize = 0;
    while i < <InlinedVector<Payload, 1>>::size(payloads) {
        if op_eq_i8_char_traits_i8_1(
            type_url,
            <basic_string<i8>>::to_string_view(
                &raw const (*<InlinedVector<Payload, 1>>::op_index_const(payloads, i)).type_url,
            ),
        ) {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(i);
        }
        i = i.wrapping_add(1);
    }
    __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
}

impl StatusRep {
    /// Payload methods correspond to the same methods in absl::Status.
    pub unsafe fn GetPayload(
        ret: *mut __Cr_optional_695cf<Cord, __optional_move_base_Cord_0>,
        this: *const Self,
        type_url: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut index = FindPayloadIndexByUrl((*this).payloads_.get(), type_url);
        if index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr_optional_695cf::<Cord, __optional_move_base_Cord_0>::ctor_Cord_ref_0(
                ret,
                &raw mut (*<InlinedVector<Payload, 1>>::op_index(
                    (*this).payloads_.op_deref(),
                    *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut index),
                ))
                .payload,
            );
            return;
        }
        *ret = __Cr_optional_695cf::<Cord, __optional_move_base_Cord_0>::__Cr_new_nullopt_t_77985(nullopt);
    }

    pub unsafe fn SetPayload(this: *mut Self, type_url: basic_string_view<i8, char_traits_i8>, payload: *mut Cord) {
        if op_eq::<InlinedVector<Payload, 1>, default_delete_Payloads>(
            (*this).payloads_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            unique_ptr_Payloads::op_assign_unique_ptr_Payloads_ref(
                &raw mut (*this).payloads_,
                &mut rt::scoped(make_unique_T_712::<InlinedVector<Payload, 1>>(<InlinedVector<Payload, 1>>::new())).0,
            );
        }
        let mut index = FindPayloadIndexByUrl((*this).payloads_.get(), type_url);
        if index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            Cord::op_assign(
                &raw mut (*<InlinedVector<Payload, 1>>::op_index(
                    (*this).payloads_.op_deref(),
                    *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut index),
                ))
                .payload,
                payload,
            );
            return;
        }
        {
            rt::temp!(t_1, Payload);
            <InlinedVector<Payload, 1>>::push_back((*this).payloads_.op_arrow(), {
                let v_2 = t_1.p();
                <basic_string<i8>>::ctor_string_view_0(&raw mut (*v_2).type_url, type_url, rt::zeroed!(allocator<i8>));
                (*v_2).payload = Cord::new(payload);
                t_1.live()
            });
        }
    }

    pub unsafe fn ErasePayload(
        this: *mut Self,
        type_url: basic_string_view<i8, char_traits_i8>,
    ) -> StatusRep_EraseResult {
        let mut index = FindPayloadIndexByUrl((*this).payloads_.get(), type_url);
        if !index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return StatusRep_EraseResult { erased: false, new_rep: Status::PointerToRep(this) };
        }
        <InlinedVector<Payload, 1>>::erase(
            (*this).payloads_.op_arrow(),
            <InlinedVector<Payload, 1>>::begin((*this).payloads_.op_arrow())
                .add(*__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut index)),
        );
        if <InlinedVector<Payload, 1>>::empty((*this).payloads_.op_arrow())
            && <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).message_)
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
        let payloads = (*this).payloads_.get();
        if !payloads.is_null() {
            let in_reverse = <InlinedVector<Payload, 1>>::size(payloads) > 1 && payloads as usize % 13 > 6;
            let mut index: usize = 0;
            while index < <InlinedVector<Payload, 1>>::size(payloads) {
                let elem = <InlinedVector<Payload, 1>>::op_index(
                    payloads,
                    if in_reverse {
                        <InlinedVector<Payload, 1>>::size(payloads).wrapping_sub(1).wrapping_sub(index)
                    } else {
                        index
                    },
                ) as *const Payload;
                visitor.call_T_T_const(
                    <basic_string<i8>>::to_string_view(&raw const (*elem).type_url),
                    &raw const (*elem).payload,
                );
                index = index.wrapping_add(1);
            }
        }
    }

    pub unsafe fn GetSourceLocations(this: *const Self) -> Span<SourceLocation> {
        MakeSpan_247b(&raw const (*this).source_locations_)
    }

    pub unsafe fn AddSourceLocation(this: *mut Self, loc: SourceLocation) {
        InlinedVector_SourceLocation_1::push_back_SourceLocation_ref(
            &raw mut (*this).source_locations_,
            &raw const loc,
        );
    }

    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self, mode: StatusToStringMode) {
        <basic_string<i8>>::ctor(ret);
        let _text = rt::guard(ret);
        {
            rt::temp!(t_1, basic_string<i8>);
            StatusCodeToString(t_1.p(), Self::code(this));
            absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                ret,
                &AlphaNum::new_allocator_i8(t_1.live()),
                &AlphaNum::new(c": ".as_ptr()),
                &AlphaNum::new_allocator_i8(Self::message(this)),
            );
        }
        let with_payload = op_and(mode, status_to_string_mode::kWithPayload) == status_to_string_mode::kWithPayload;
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
        let with_source_location =
            op_and(mode, status_to_string_mode::kWithSourceLocation) == status_to_string_mode::kWithSourceLocation;
        if with_source_location && !InlinedVector_SourceLocation_1::empty(&raw const (*this).source_locations_) {
            let whitespace: basic_string_view<i8, char_traits_i8> =
                if (HashImpl::<i32> { _empty: 0, _of: std::marker::PhantomData }).call(42) % 2 == 0 {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c" ".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    }
                };
            absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                ret,
                &AlphaNum::new(c"\n=== Source Location Trace: ===".as_ptr()),
                &AlphaNum::new_string_view(whitespace),
                &AlphaNum::new(c"\n".as_ptr()),
            );
            let range_1 = Self::GetSourceLocations(this);
            for loc in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::local!(t_2, AlphaNum);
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
        core::mem::forget(_text);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep_ToString_Lambda {
    pub printer: *mut Option<unsafe fn(*mut optional_string, basic_string_view<i8, char_traits_i8>, *const Cord)>,
    pub text: *mut basic_string<i8>,
}

impl StatusRep_ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: basic_string_view<i8, char_traits_i8>, payload: *const Cord) {
        let mut result = optional_string::__Cr_new_5e35f();
        let _result = rt::guard(&raw mut result);
        if (*(*this).printer).is_some() {
            {
                rt::temp!(t_1, optional_string);
                rt::known(*(*this).printer)(t_1.p(), type_url, payload);
                optional_string::__Cr_op_assign_optional_string_ref_da719(&raw mut result, t_1.live());
            }
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            StrAppend(
                (*this).text,
                &AlphaNum::new(c" [".as_ptr()),
                &AlphaNum::new_string_view(type_url),
                &AlphaNum::new(c"='".as_ptr()),
                &AlphaNum::new_allocator_i8({
                    if __optional_storage_base_string::__Cr_has_value_const_c7ad7(
                        &raw const result.base.base.base.base.base,
                    ) {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                            t_2.p(),
                            optional_string::__Cr_op_deref_6c06b(&raw mut result),
                        );
                    } else {
                        CHexEscape(
                            t_2.p(),
                            <basic_string<i8>>::to_string_view({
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
        let this_payloads = (*this).payloads_.get() as *const InlinedVector<Payload, 1>;
        let other_payloads = (*other).payloads_.get() as *const InlinedVector<Payload, 1>;
        let mut no_payloads = <InlinedVector<Payload, 1>>::new();
        let _no_payloads = rt::guard(&raw mut no_payloads);
        let mut larger_payloads: *const InlinedVector<Payload, 1> =
            if !this_payloads.is_null() { this_payloads } else { &raw const no_payloads };
        let mut smaller_payloads: *const InlinedVector<Payload, 1> =
            if !other_payloads.is_null() { other_payloads } else { &raw const no_payloads };
        if <InlinedVector<Payload, 1>>::size(larger_payloads) < <InlinedVector<Payload, 1>>::size(smaller_payloads) {
            __Cr_swap_T_T_41_4e003::<*const InlinedVector<Payload, 1>>(
                &raw mut larger_payloads,
                &raw mut smaller_payloads,
            );
        }
        if <InlinedVector<Payload, 1>>::size(larger_payloads)
            .wrapping_sub(<InlinedVector<Payload, 1>>::size(smaller_payloads))
            > 1
        {
            return false;
        }
        // Payloads can be ordered differently, so we can't just compare payload
        // vectors.
        for payload in rt::each(
            <InlinedVector<Payload, 1>>::absl_begin_const_9bb1d(larger_payloads),
            <InlinedVector<Payload, 1>>::absl_end_const_ea4d5(larger_payloads),
        ) {
            let mut found = false;
            for other_payload in rt::each(
                <InlinedVector<Payload, 1>>::absl_begin_const_9bb1d(smaller_payloads),
                <InlinedVector<Payload, 1>>::absl_end_const_ea4d5(smaller_payloads),
            ) {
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

    /// Returns an equivalent heap allocated StatusRep with refcount 1.
    ///
    /// If `new_message` is provided, the message will be replaced with the new
    /// message.
    pub unsafe fn Clone_(
        this: *const Self,
        new_message: optional_ref_string_view,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> *mut Self {
        // Optimization: no need to create a clone if we already have a refcount of 1.
        if <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(this as *mut Self)).ref_.base.base,
            memory_order_acquire,
        ) == 1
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
        let mut payloads = unique_ptr_Payloads::new_157();
        let _payloads = rt::guard(&raw mut payloads);
        if include_payloads && (*this).payloads_.to_bool() {
            unique_ptr_Payloads::op_assign_unique_ptr_Payloads_ref(
                &raw mut payloads,
                &mut rt::scoped(make_unique_Payloads_0((*this).payloads_.op_deref())).0,
            );
        }
        let new_rep = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            new_rep,
            (*this).code_,
            new_message.value_or_string_ref(&raw const (*this).message_),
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

    /// Same as Clone(), but also removes a reference to `this`. `this` is not safe
    /// to be used after calling as it may have been deleted.
    pub unsafe fn CloneAndUnref_optional_ref_string_view(
        this: *const Self,
        new_message: optional_ref_string_view,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> *mut Self {
        let new_rep = Self::Clone_(
            this,
            new_message,
            /* include_payloads= */ include_payloads,
            /* include_source_locations= */ include_source_locations,
        );
        if new_rep as *const Self != this {
            Self::Unref(this);
        }
        new_rep
    }
}

/// Convert canonical code to a value known to this binary.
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
    rt::temp!(t_2, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    let t_3 = AlphaNum::new(prefix);
    let t_4 = AlphaNum::new(c" (".as_ptr());
    Status::ToString(t_2.p(), status, status_to_string_mode::kWithEverything);
    let t_5 = AlphaNum::new_allocator_i8(t_2.live());
    let t_6 = AlphaNum::new(c")".as_ptr());
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
        p_1,
        &raw const t_3,
        &raw const t_4,
        &raw const t_5,
        &raw const t_6,
    );
    <basic_string<i8>>::__Cr_c_str_const_e0295(IgnoreLeak_string(p_1))
}

/// Container for status payloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload {
    pub type_url: basic_string<i8>,
    pub payload: Cord,
}

impl rt::Destroy for Payload {
    #[inline(always)]
    unsafe fn destroy(this: *mut Payload) { Payload::dtor(this) }
}

impl Payload {
    #[inline]
    pub unsafe fn status_internal_ctor_Payload_ref_12126(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_url, &raw const (*p1).type_url);
        Cord::ctor(&raw mut (*this).payload, &raw const (*p1).payload);
    }

    #[inline]
    pub unsafe fn status_internal_ctor_Payload_ref_34e7c(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_url, &raw mut (*p1).type_url);
        (*this).payload = Cord::new(&raw mut (*p1).payload);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).type_url, &raw mut (*p1).type_url);
        Cord::op_assign(&raw mut (*this).payload, &raw mut (*p1).payload);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Cord::dtor(&raw mut (*this).payload);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_url);
    }
}

/// Reference-counted representation of Status data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep {
    pub ref_: atomic_i32,
    pub code_: StatusCode,
    /// As an internal implementation detail, we guarantee that if status.message()
    /// is non-empty, then the resulting string_view is null terminated.
    /// This is required to implement 'StatusMessageAsCStr(...)'
    ///
    /// NOTE: if most statuses are constructed with messages that are either empty
    /// or so long they don't fit in the std::string's local storage (small string
    /// optimization), replacing std::string with an entirely heap-allocated
    /// string might save memory at scale.
    pub message_: basic_string<i8>,
    pub source_locations_: InlinedVector_SourceLocation_1,
    pub payloads_: unique_ptr_Payloads,
}

impl StatusRep {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Payloads::__Cr_dtor_1f589(&raw mut (*this).payloads_);
        InlinedVector_SourceLocation_1::absl_dtor_90830(&raw mut (*this).source_locations_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        code_arg: StatusCode,
        message_arg: basic_string_view<i8, char_traits_i8>,
        mut payloads_arg: unique_ptr_Payloads,
    ) {
        let _payloads_arg = rt::guard(&raw mut payloads_arg);
        (*this).ref_ = atomic_i32::__Cr_new_T_c444d(1);
        (*this).code_ = code_arg;
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).message_, message_arg, rt::zeroed!(allocator<i8>));
        (*this).source_locations_ = InlinedVector_SourceLocation_1::new();
        (*this).payloads_ = unique_ptr_Payloads::new(&raw mut payloads_arg);
    }

    #[inline]
    pub unsafe fn ctor_string_void(
        this: *mut Self,
        code_arg: StatusCode,
        message_arg: *mut basic_string<i8>,
        mut payloads_arg: unique_ptr_Payloads,
    ) {
        let _payloads_arg = rt::guard(&raw mut payloads_arg);
        (*this).ref_ = atomic_i32::__Cr_new_T_c444d(1);
        (*this).code_ = code_arg;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message_, message_arg);
        (*this).source_locations_ = InlinedVector_SourceLocation_1::new();
        (*this).payloads_ = unique_ptr_Payloads::new(&raw mut payloads_arg);
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> StatusCode { (*this).code_ }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).message_ }

    /// Ref and unref are const to allow access through a const pointer, and are
    /// used during copying operations.
    #[inline]
    pub unsafe fn Ref(this: *const Self) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(&raw mut (*(this as *mut Self)).ref_.base, 1, memory_order_relaxed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep_EraseResult {
    pub erased: bool,
    pub new_rep: usize,
}
