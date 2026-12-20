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
    c_hex_escape, str_append_with_b_and_c, str_append_with_b_and_c_and_d, str_cat_with_c_and_d, to_string,
};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::absl::debugging::leak_check::ignore_leak;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::strings::cord::{Cord, ne};
use crate::lib::absl::strings::str_cat::{AlphaNum, str_append};
use crate::lib::absl::types::optional_ref::optional_ref;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::absl::types::span::{Span, make_span};
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique, make_unique_payloads, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalCord, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::swap_mut;
use crate::src::baseline::baseline_compiler::Call;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::{InlinedVector, Payloads};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::StorageDataSourceLocation;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, StatusToStringMode, bitand, status_code_to_string, status_to_string_mode,
};
use crate::third_party::abseil_cpp::absl::status::status_payload_printer::get_status_payload_printer;

/// Container for status payloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload {
    pub type_url: string,
    pub payload: Cord,
}

impl Payload {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            type_url: string::new_move(&raw mut (*other).type_url),
            payload: Cord::new_move(&raw mut (*other).payload),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).type_url = string::new_copy(&raw const (*other).type_url);
        Cord::construct_copy(&raw mut (*this).payload, &raw const (*other).payload);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).type_url, &raw mut (*other).type_url);
        Cord::assign_move(&raw mut (*this).payload, &raw mut (*other).payload);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Cord::destroy(&raw mut (*this).payload);
        string::destroy(&raw mut (*this).type_url);
    }
}

rt::forward!(Payload as NewWithZone<*mut Payload, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Payload as ConstructMove<*const Payload, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(Payload as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for Payload {
    #[inline(always)]
    unsafe fn destroy(this: *mut Payload) { Payload::destroy(this) }
}

/// Reference-counted representation of Status data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep {
    pub ref_: atomic<i32, AtomicBaseTrue<i32>>,
    pub code: StatusCode,
    /// As an internal implementation detail, we guarantee that if status.message()
    /// is non-empty, then the resulting string_view is null terminated.
    /// This is required to implement 'StatusMessageAsCStr(...)'
    ///
    /// NOTE: if most statuses are constructed with messages that are either empty
    /// or so long they don't fit in the std::string's local storage (small string
    /// optimization), replacing std::string with an entirely heap-allocated
    /// string might save memory at scale.
    pub message: string,
    pub source_locations: InlinedVector<SourceLocation, 1, StorageDataSourceLocation>,
    pub payloads: unique_ptr<Payloads, default_delete<Payloads>>,
}

impl StatusRep {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Payloads, default_delete<Payloads>>::destroy_2::<()>(&raw mut (*this).payloads);
        InlinedVector::<SourceLocation, 1, StorageDataSourceLocation>::destroy(&raw mut (*this).source_locations);
        string::destroy(&raw mut (*this).message);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EraseResult {
    pub erased: bool,
    pub new_rep: usize,
}

impl StatusRep {
    #[inline]
    pub unsafe fn new(
        code_arg: StatusCode,
        message_arg: string_view,
        mut payloads_arg: unique_ptr<Payloads, default_delete<Payloads>>,
    ) -> Self {
        let _payloads_arg = rt::guard(&raw mut payloads_arg);
        Self {
            ref_: atomic::<i32, AtomicBaseTrue<i32>>::from_d(1),
            code: code_arg,
            message: string::with_t(message_arg, rt::zeroed!(allocator<i8>)),
            source_locations: InlinedVector::<SourceLocation, 1, StorageDataSourceLocation>::new(),
            payloads: unique_ptr::<Payloads, default_delete<Payloads>>::new_move(&raw mut payloads_arg),
        }
    }

    #[inline]
    pub unsafe fn new_string(
        code_arg: StatusCode,
        message_arg: *mut string,
        mut payloads_arg: unique_ptr<Payloads, default_delete<Payloads>>,
    ) -> Self {
        let _payloads_arg = rt::guard(&raw mut payloads_arg);
        Self {
            ref_: atomic::<i32, AtomicBaseTrue<i32>>::from_d(1),
            code: code_arg,
            message: string::new_move(message_arg),
            source_locations: InlinedVector::<SourceLocation, 1, StorageDataSourceLocation>::new(),
            payloads: unique_ptr::<Payloads, default_delete<Payloads>>::new_move(&raw mut payloads_arg),
        }
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> StatusCode { (*this).code }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const string { &raw const (*this).message }

    /// Ref and unref are const to allow access through a const pointer, and are
    /// used during copying operations.
    #[inline]
    pub unsafe fn ref_(this: *const Self) {
        AtomicBaseTrue::<i32>::fetch_add(&raw mut (*(this as *mut Self)).ref_.base, 1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn unref(this: *const Self) {
        // Fast path: if ref==1, there is no need for a RefCountDec (since
        // this is the only reference and therefore no other thread is
        // allowed to be mucking with r).
        if __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*(this as *mut Self)).ref_.base.base,
            MEMORY_ORDER_ACQUIRE,
        ) == 1
            || AtomicBaseTrue::<i32>::fetch_sub(&raw mut (*(this as *mut Self)).ref_.base, 1, MEMORY_ORDER_ACQ_REL)
                .wrapping_sub(1)
                == 0
        {
            if !(this as *mut Self).is_null() {
                Self::destroy(this as *mut Self);
                rt::operator_delete(this as *mut rt::c_void);
            }
        }
    }
}

pub unsafe fn find_payload_index_by_url(payloads: *const Payloads, type_url: string_view) -> optional<usize> {
    if payloads.is_null() {
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    let mut i: usize = 0;
    while i < Payloads::size(payloads) {
        if eq(type_url, string::to_string_view(&raw const (*Payloads::index(payloads, i)).type_url)) {
            return optional::from_v(i);
        }
        i = i.wrapping_add(1);
    }
    optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
}

impl StatusRep {
    /// Payload methods correspond to the same methods in absl::Status.
    pub unsafe fn get_payload(ret: *mut OptionalCord, this: *const Self, type_url: string_view) {
        let mut index = find_payload_index_by_url((*this).payloads.get(), type_url);
        if index.base.base.base.base.base.has_value() {
            OptionalCord::construct_from_v_ref(
                ret,
                &raw mut (*Payloads::index_mut(
                    (*this).payloads.deref(),
                    *optional::<usize>::value_mut(&raw mut index),
                ))
                .payload,
            );
            return;
        }
        *ret = OptionalCord::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn set_payload(this: *mut Self, type_url: string_view, payload: *mut Cord) {
        if eq_unique_ptr::<Payloads, default_delete<Payloads>>((*this).payloads, std::ptr::null_mut::<rt::c_void>()) {
            unique_ptr::<Payloads, default_delete<Payloads>>::assign_move_unique_ptr(
                &raw mut (*this).payloads,
                &mut rt::scoped(make_unique::<Payloads, unique_ptr<Payloads, default_delete<Payloads>>>(
                    Payloads::new(),
                ))
                .0,
            );
        }
        let mut index = find_payload_index_by_url((*this).payloads.get(), type_url);
        if index.base.base.base.base.base.has_value() {
            Cord::assign_move(
                &raw mut (*Payloads::index_mut(
                    (*this).payloads.deref(),
                    *optional::<usize>::value_mut(&raw mut index),
                ))
                .payload,
                payload,
            );
            return;
        }
        Payloads::push_back_payload(
            (*this).payloads.arrow(),
            &mut rt::scoped(Payload {
                type_url: string::with_t(type_url, rt::zeroed!(allocator<i8>)),
                payload: Cord::new_move(payload),
            })
            .0,
        );
    }

    pub unsafe fn erase_payload(this: *mut Self, type_url: string_view) -> EraseResult {
        let mut index = find_payload_index_by_url((*this).payloads.get(), type_url);
        if !index.base.base.base.base.base.has_value() {
            return EraseResult { erased: false, new_rep: Status::pointer_to_rep(this) };
        }
        Payloads::erase(
            (*this).payloads.arrow(),
            Payloads::begin_mut((*this).payloads.arrow()).add(*optional::<usize>::value_mut(&raw mut index)),
        );
        if Payloads::empty((*this).payloads.arrow())
            && string::empty(&raw const (*this).message)
            && !matches!((*this).code, StatusCode::Ok)
        {
            // Special case: If this can be represented inlined, it MUST be inlined
            // (== depends on this behavior). An out-of-line StatusRep with
            // StatusCode::Ok originates from Status::make_non_ok_status_with_ok_code and
            // must stay out-of-line so it does not become ok_status().
            let result = EraseResult { erased: true, new_rep: Status::code_to_inlined_rep((*this).code) };
            Self::unref(this);
            return result;
        }
        EraseResult { erased: true, new_rep: Status::pointer_to_rep(this) }
    }

    pub unsafe fn for_each_payload(
        this: *const Self,
        visitor: FunctionRef<unsafe fn(usize, string_view, *const Cord)>,
    ) {
        let payloads = (*this).payloads.get();
        if !payloads.is_null() {
            let in_reverse = Payloads::size(payloads) > 1 && payloads as usize % 13 > 6;
            let mut index: usize = 0;
            while index < Payloads::size(payloads) {
                let elem = Payloads::index_mut(
                    payloads,
                    if in_reverse { Payloads::size(payloads).wrapping_sub(1).wrapping_sub(index) } else { index },
                ) as *const Payload;
                visitor.call(string::to_string_view(&raw const (*elem).type_url), &raw const (*elem).payload);
                index += 1;
            }
        }
    }

    pub unsafe fn get_source_locations(this: *const Self) -> Span<SourceLocation> {
        make_span(&raw const (*this).source_locations)
    }

    pub unsafe fn add_source_location(this: *mut Self, loc: SourceLocation) {
        InlinedVector::<SourceLocation, 1, StorageDataSourceLocation>::push_back(
            &raw mut (*this).source_locations,
            &raw const loc,
        );
    }

    pub unsafe fn to_string(ret: *mut string, this: *const Self, mode: StatusToStringMode) {
        *ret = string::new();
        let _text = rt::guard(ret);
        {
            rt::temp!(t, string);
            status_code_to_string(t.p(), Self::code(this));
            str_append_with_b_and_c(
                ret,
                &AlphaNum::from_string(t.live()),
                &AlphaNum::new(c": ".as_ptr()),
                &AlphaNum::from_string(Self::message(this)),
            );
        }
        let with_payload = bitand(mode, status_to_string_mode::WITH_PAYLOAD) == status_to_string_mode::WITH_PAYLOAD;
        if with_payload {
            let mut printer = get_status_payload_printer();
            Self::for_each_payload(
                this,
                FunctionRef::<unsafe fn(usize, string_view, *const Cord)>::new::<
                    *mut StatusRepToStringClosure,
                    StatusRepToStringClosure,
                >(&mut StatusRepToStringClosure { printer: &raw mut printer, text: ret }),
            );
        }
        let with_source_location =
            bitand(mode, status_to_string_mode::WITH_SOURCE_LOCATION) == status_to_string_mode::WITH_SOURCE_LOCATION;
        if with_source_location
            && !InlinedVector::<SourceLocation, 1, StorageDataSourceLocation>::empty(
                &raw const (*this).source_locations,
            )
        {
            let whitespace: string_view =
                if (HashImpl::<i32> { _empty: 0, _of: std::marker::PhantomData }).call_i32(42) % 2 == 0 {
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
                } else {
                    string_view::of(c" ")
                };
            str_append_with_b_and_c(
                ret,
                &AlphaNum::new(c"\n=== Source Location Trace: ===".as_ptr()),
                &AlphaNum::from_string_view(whitespace),
                &AlphaNum::new(c"\n".as_ptr()),
            );
            let range = Self::get_source_locations(this);
            for loc in rt::values(range.begin(), range.end()) {
                {
                    rt::local!(t, AlphaNum);
                    str_append_with_b_and_c_and_d(
                        ret,
                        &AlphaNum::new(loc.file_name()),
                        &AlphaNum::new(c":".as_ptr()),
                        {
                            AlphaNum::construct_from_u32(t, loc.line());
                            t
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
pub struct StatusRepToStringClosure {
    pub printer: *mut Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
    pub text: *mut string,
}

impl StatusRepToStringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: string_view, payload: *const Cord) {
        rt::scoped!(OptionalStringBasicString, result = OptionalStringBasicString::new());
        if (*(*this).printer).is_some() {
            {
                rt::temp!(t, OptionalStringBasicString);
                rt::known(*(*this).printer)(t.p(), type_url, payload);
                OptionalStringBasicString::assign_move(&raw mut result, t.live());
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            str_append(
                (*this).text,
                &AlphaNum::new(c" [".as_ptr()),
                &AlphaNum::from_string_view(type_url),
                &AlphaNum::new(c"='".as_ptr()),
                &AlphaNum::from_string({
                    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
                        &raw const result.base.base.base.base.base,
                    ) {
                        *t_2.p() = string::new_copy(OptionalStringBasicString::deref_mut(&raw mut result));
                    } else {
                        c_hex_escape(
                            t_2.p(),
                            string::to_string_view({
                                to_string(t.p(), payload);
                                t.live()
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

rt::forward!(StatusRepToStringClosure as Call<string_view, *const Cord>: call(this: *const Self, type_url: string_view, payload: *const Cord) = Self::call);

impl StatusRep {
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).code != (*other).code {
            return false;
        }
        if !crate::lib::string::eq(&raw const (*this).message, &raw const (*other).message) {
            return false;
        }
        let this_payloads = (*this).payloads.get() as *const Payloads;
        let other_payloads = (*other).payloads.get() as *const Payloads;
        rt::scoped!(Payloads, no_payloads = Payloads::new());
        let mut larger_payloads: *const Payloads =
            if !this_payloads.is_null() { this_payloads } else { &raw const no_payloads };
        let mut smaller_payloads: *const Payloads =
            if !other_payloads.is_null() { other_payloads } else { &raw const no_payloads };
        if Payloads::size(larger_payloads) < Payloads::size(smaller_payloads) {
            swap_mut::<*const Payloads>(&raw mut larger_payloads, &raw mut smaller_payloads);
        }
        if Payloads::size(larger_payloads).wrapping_sub(Payloads::size(smaller_payloads)) > 1 {
            return false;
        }
        // Payloads can be ordered differently, so we can't just compare payload
        // vectors.
        for payload in rt::each(Payloads::begin(larger_payloads), Payloads::end(larger_payloads)) {
            let mut found = false;
            for other_payload in rt::each(Payloads::begin(smaller_payloads), Payloads::end(smaller_payloads)) {
                if crate::lib::string::eq(&raw const (*payload).type_url, &raw const (*other_payload).type_url) {
                    if ne(&raw const (*payload).payload, &raw const (*other_payload).payload) {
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
    pub unsafe fn clone(
        this: *const Self,
        new_message: optional_ref,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> *mut Self {
        // Optimization: no need to create a clone if we already have a refcount of 1.
        if __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*(this as *mut Self)).ref_.base.base,
            MEMORY_ORDER_ACQUIRE,
        ) == 1
            && !new_message.has_value()
            && include_payloads
            && include_source_locations
        {
            // All StatusRep instances are heap allocated and mutable, therefore this
            // const_cast will never cast away const from a stack instance.
            //
            // clone_and_unref is the only method that doesn't involve an external cast to
            // get a mutable StatusRep* from the uintptr_t rep stored in Status.
            return this as *mut Self;
        }
        rt::scoped!(unique_ptr<Payloads, default_delete<Payloads>>, payloads = unique_ptr::<Payloads, default_delete<Payloads>>::new());
        if include_payloads && (*this).payloads.to_bool() {
            unique_ptr::<Payloads, default_delete<Payloads>>::assign_move_unique_ptr(
                &raw mut payloads,
                &mut rt::scoped(make_unique_payloads((*this).payloads.deref())).0,
            );
        }
        let new_rep = rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(
                (*this).code,
                new_message.value_or(&raw const (*this).message),
                unique_ptr::<Payloads, default_delete<Payloads>>::new_move(&raw mut payloads),
            ),
        );
        if include_source_locations {
            InlinedVector::<SourceLocation, 1, StorageDataSourceLocation>::assign_inlined_vector(
                &raw mut (*new_rep).source_locations,
                &raw const (*this).source_locations,
            );
        }
        new_rep
    }

    pub unsafe fn clone_and_unref(this: *const Self) -> *mut Self {
        Self::clone_and_unref_with_new_message(this, optional_ref::new(NULLOPT), true, true)
    }

    /// Same as Clone(), but also removes a reference to `this`. `this` is not safe
    /// to be used after calling as it may have been deleted.
    pub unsafe fn clone_and_unref_with_new_message(
        this: *const Self,
        new_message: optional_ref,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> *mut Self {
        let new_rep = Self::clone(
            this,
            new_message,
            /* include_payloads= */ include_payloads,
            /* include_source_locations= */ include_source_locations,
        );
        if new_rep as *const Self != this {
            Self::unref(this);
        }
        new_rep
    }
}

/// Convert canonical code to a value known to this binary.
pub unsafe fn map_to_local_code(value: i32) -> StatusCode {
    let code = StatusCode::from_raw(value);
    match code {
        StatusCode::Ok
        | StatusCode::Cancelled
        | StatusCode::Unknown
        | StatusCode::InvalidArgument
        | StatusCode::DeadlineExceeded
        | StatusCode::NotFound
        | StatusCode::AlreadyExists
        | StatusCode::PermissionDenied
        | StatusCode::ResourceExhausted
        | StatusCode::FailedPrecondition
        | StatusCode::Aborted
        | StatusCode::OutOfRange
        | StatusCode::Unimplemented
        | StatusCode::Internal
        | StatusCode::Unavailable
        | StatusCode::DataLoss
        | StatusCode::Unauthenticated => code,
        _ => StatusCode::Unknown,
    }
}

pub unsafe fn make_check_fail_string(status: *const Status, prefix: *const i8) -> *const i8 {
    // There's no need to free this string since the process is crashing.
    rt::temp!(t, string);
    let p = rt::operator_new(size_of::<string>()) as *mut string;
    let t_2 = AlphaNum::new(prefix);
    let t_3 = AlphaNum::new(c" (".as_ptr());
    Status::to_string(t.p(), status, status_to_string_mode::WITH_EVERYTHING);
    let t_4 = AlphaNum::from_string(t.live());
    let t_5 = AlphaNum::new(c")".as_ptr());
    str_cat_with_c_and_d(p, &raw const t_2, &raw const t_3, &raw const t_4, &raw const t_5);
    string::c_str(ignore_leak(p))
}
