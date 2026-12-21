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

use std::marker::PhantomData;
use crate::imports::{
    c_hex_escape, str_append_with_alpha_num_and_alpha_num, str_append_with_alpha_num_and_alpha_num_and_alpha_num,
    str_cat_with_alpha_num_and_alpha_num, to_string,
};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::debugging::leak_check::ignore_leak;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::strings::cord::{Cord, ne};
use crate::lib::absl::strings::str_cat::{AlphaNum, str_append};
use crate::lib::absl::types::optional_ref::optional_ref;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::absl::types::span::{Span, make_span};
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique, make_unique_payloads, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalCord, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::swap_mut;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::{InlinedVector, Payloads};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::StorageDataSourceLocation;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, StatusToStringMode, bitand, status_code, status_code_to_string, status_to_string_mode,
};
use crate::third_party::abseil_cpp::absl::status::status_payload_printer::get_status_payload_printer;
use rt::{Place as _, Ptr, Text as _};

/// Container for status payloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload {
    pub type_url: string,
    pub payload: Cord,
}

impl Payload {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().type_url = string::new_copy(other.type_url.p());
        self.payload.construct_copy(other.payload.p());
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { type_url: string::new_move(other.type_url.p()), payload: Cord::new_move(other.payload.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.type_url.assign_move(other.type_url.p());
        self.payload.assign_move(other.payload.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.payload.destroy();
        self.type_url.destroy();
    }
}

rt::forward!(Payload as NewWithZone<Ptr<Payload>, false, (), (), (), false>: new(other: Ptr<Payload>) -> Self = Self::new_move);

impl rt::Destroy for Payload {
    #[inline(always)]
    unsafe fn destroy(this: *mut Payload) { Payload::destroy(&*this) }
}

/// Reference-counted representation of Status data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusRep {
    pub ref_: atomic<i32, __atomic_base<i32>>,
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
    pub unsafe fn destroy(&self) {
        self.payloads.destroy::<(), (), (), ()>();
        self.source_locations.destroy();
        self.message.destroy();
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
        let _payloads_arg = rt::guard(payloads_arg.p());
        Self {
            ref_: atomic::from_value(1),
            code: code_arg,
            message: string::with_string_view(message_arg, rt::zeroed!(allocator<i8>)),
            source_locations: InlinedVector::new(),
            payloads: unique_ptr::new_move(payloads_arg.p()),
        }
    }

    #[inline]
    pub unsafe fn new_string(
        code_arg: StatusCode,
        message_arg: Ptr<string>,
        mut payloads_arg: unique_ptr<Payloads, default_delete<Payloads>>,
    ) -> Self {
        let _payloads_arg = rt::guard(payloads_arg.p());
        Self {
            ref_: atomic::from_value(1),
            code: code_arg,
            message: string::new_move(message_arg),
            source_locations: InlinedVector::new(),
            payloads: unique_ptr::new_move(payloads_arg.p()),
        }
    }

    #[inline]
    pub unsafe fn code(&self) -> StatusCode { self.code }

    #[inline]
    pub unsafe fn message(&self) -> Ptr<string> { self.message.p() }

    /// Ref and unref are const to allow access through a const pointer, and are
    /// used during copying operations.
    #[inline]
    pub unsafe fn ref_(&self) { self.ref_.fetch_add(1, MEMORY_ORDER_RELAXED); }

    pub unsafe fn unref(&self) {
        // Fast path: if ref==1, there is no need for a RefCountDec (since
        // this is the only reference and therefore no other thread is
        // allowed to be mucking with r).
        if self.ref_.load(MEMORY_ORDER_ACQUIRE) == 1
            || self.ref_.fetch_sub(1, MEMORY_ORDER_ACQ_REL).wrapping_sub(1) == 0
        {
            if !self.p().is_null() {
                self.destroy();
                rt::operator_delete(self.p().cast::<rt::c_void>());
            }
        }
    }
}

pub unsafe fn find_payload_index_by_url(payloads: Ptr<Payloads>, type_url: string_view) -> optional_2<usize> {
    if payloads.is_null() {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let mut i: usize = 0;
    while i < payloads.size() {
        if eq(type_url, payloads.index(i).type_url.to_basic_string_view()) {
            return optional_2::from_value(i);
        }
        i = i.wrapping_add(1);
    }
    optional_2::from_nullopt_t(NULLOPT)
}

impl StatusRep {
    /// Payload methods correspond to the same methods in absl::Status.
    pub unsafe fn get_payload(&self, ret: Ptr<OptionalCord>, type_url: string_view) {
        let index = find_payload_index_by_url(self.payloads.get(), type_url);
        if index.has_value() {
            ret.construct_from_value_ref(self.payloads.deref().index_mut(*index.value_mut()).payload.p());
            return;
        }
        *ret.m() = OptionalCord::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn set_payload(&self, type_url: string_view, payload: Ptr<Cord>) {
        if eq_unique_ptr(self.payloads, Ptr::null()) {
            self.payloads.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<Payloads, default_delete<Payloads>>>(Payloads::new())).0,
            ));
        }
        let index = find_payload_index_by_url(self.payloads.get(), type_url);
        if index.has_value() {
            self.payloads.deref().index_mut(*index.value_mut()).payload.assign_move(payload);
            return;
        }
        self.payloads.push_back_payload(Ptr::to(
            &mut rt::scoped(Payload {
                type_url: string::with_string_view(type_url, rt::zeroed!(allocator<i8>)),
                payload: Cord::new_move(payload),
            })
            .0,
        ));
    }

    pub unsafe fn erase_payload(&self, type_url: string_view) -> EraseResult {
        let index = find_payload_index_by_url(self.payloads.get(), type_url);
        if !index.has_value() {
            return EraseResult { erased: false, new_rep: Status::pointer_to_rep(self.p()) };
        }
        self.payloads.erase(self.payloads.begin_mut().add(*index.value_mut()));
        if self.payloads.empty() && self.message.empty() && self.code != status_code::OK {
            // Special case: If this can be represented inlined, it MUST be inlined
            // (== depends on this behavior). An out-of-line StatusRep with
            // StatusCode::OK originates from Status::make_non_ok_status_with_ok_code and
            // must stay out-of-line so it does not become ok_status().
            let result = EraseResult { erased: true, new_rep: Status::code_to_inlined_rep(self.code) };
            self.unref();
            return result;
        }
        EraseResult { erased: true, new_rep: Status::pointer_to_rep(self.p()) }
    }

    pub unsafe fn for_each_payload(&self, visitor: FunctionRef<unsafe fn(usize, string_view, *const Cord)>) {
        let payloads = self.payloads.get();
        if !payloads.is_null() {
            let in_reverse = payloads.size() > 1 && payloads.raw() as usize % 13 > 6;
            let mut index: usize = 0;
            while index < payloads.size() {
                let elem = payloads.index_mut(if in_reverse {
                    payloads.size().wrapping_sub(1).wrapping_sub(index)
                } else {
                    index
                });
                visitor.call_string_view(elem.type_url.to_basic_string_view(), elem.payload.p());
                index += 1;
            }
        }
    }

    pub unsafe fn get_source_locations(&self) -> Span<SourceLocation> { make_span(self.source_locations.p()) }

    pub unsafe fn add_source_location(&self, loc: SourceLocation) { self.source_locations.push_back(loc.p()); }

    pub unsafe fn to_string(&self, ret: Ptr<string>, mode: StatusToStringMode) {
        *ret.m() = string::new();
        let _text = rt::guard(ret);
        {
            rt::object!(string, t = status_code_to_string(self.code()));
            str_append_with_alpha_num_and_alpha_num(
                ret.raw(),
                Ptr::to(&mut AlphaNum::from_string(t)).raw(),
                Ptr::to(&mut AlphaNum::new(c": ".p())).raw(),
                Ptr::to(&mut AlphaNum::from_string(self.message())).raw(),
            );
        }
        let with_payload = bitand(mode, status_to_string_mode::WITH_PAYLOAD) == status_to_string_mode::WITH_PAYLOAD;
        if with_payload {
            let printer = get_status_payload_printer();
            self.for_each_payload(rt::function_ref!(move |type_url: string_view, payload: Ptr<Cord>| {
                rt::scoped!(OptionalStringBasicString, result = OptionalStringBasicString::new());
                if printer.is_some() {
                    rt::temp!(t, OptionalStringBasicString);
                    result.assign_move_string({
                        rt::known(printer)(t.p().raw(), type_url, payload.raw());
                        t.live()
                    });
                }
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                str_append(
                    ret,
                    Ptr::to(&mut AlphaNum::new(c" [".p())),
                    Ptr::to(&mut AlphaNum::from_string_view(type_url)),
                    Ptr::to(&mut AlphaNum::new(c"='".p())),
                    Ptr::to(&mut AlphaNum::from_string({
                        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&result.base)
                        {
                            *t_2.p().m() = string::new_copy(result.deref_mut());
                        } else {
                            to_string(t.p().raw(), payload.raw());
                            c_hex_escape(t_2.p().raw(), rt::same_bytes(t.live().to_basic_string_view()));
                        }
                        t_2.live()
                    })),
                    Ptr::to(&mut AlphaNum::new(c"']".p())),
                );
            }));
        }
        let with_source_location =
            bitand(mode, status_to_string_mode::WITH_SOURCE_LOCATION) == status_to_string_mode::WITH_SOURCE_LOCATION;
        if with_source_location && !self.source_locations.empty() {
            let whitespace: string_view = if (HashImpl::<i32> { _empty: 0, _of: PhantomData }).call_2(42) % 2 == 0 {
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            } else {
                string_view::of(c" ")
            };
            str_append_with_alpha_num_and_alpha_num(
                ret.raw(),
                Ptr::to(&mut AlphaNum::new(c"\n=== Source Location Trace: ===".p())).raw(),
                Ptr::to(&mut AlphaNum::from_string_view(whitespace)).raw(),
                Ptr::to(&mut AlphaNum::new(c"\n".p())).raw(),
            );
            let range = self.get_source_locations();
            for loc in rt::values(range.begin(), range.end()) {
                rt::local!(t, AlphaNum);
                str_append_with_alpha_num_and_alpha_num_and_alpha_num(
                    ret.raw(),
                    Ptr::to(&mut AlphaNum::new(loc.file_name())).raw(),
                    Ptr::to(&mut AlphaNum::new(c":".p())).raw(),
                    ({
                        t.construct_from_u32(loc.line());
                        t
                    })
                    .raw(),
                    Ptr::to(&mut AlphaNum::new(c"\n".p())).raw(),
                );
            }
        }
        core::mem::forget(_text);
    }

    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.code != other.code {
            return false;
        }
        if !crate::lib::string::eq(self.message.p(), other.message.p()) {
            return false;
        }
        let this_payloads = self.payloads.get();
        let other_payloads = other.payloads.get();
        rt::scoped!(Payloads, no_payloads = Payloads::new());
        let mut larger_payloads: Ptr<Payloads> = if !this_payloads.is_null() { this_payloads } else { no_payloads.p() };
        let mut smaller_payloads: Ptr<Payloads> =
            if !other_payloads.is_null() { other_payloads } else { no_payloads.p() };
        if larger_payloads.size() < smaller_payloads.size() {
            swap_mut(larger_payloads.p(), smaller_payloads.p());
        }
        if larger_payloads.size().wrapping_sub(smaller_payloads.size()) > 1 {
            return false;
        }
        // Payloads can be ordered differently, so we can't just compare payload
        // vectors.
        for payload in rt::each(larger_payloads.begin(), larger_payloads.end()) {
            let mut found = false;
            for other_payload in rt::each(smaller_payloads.begin(), smaller_payloads.end()) {
                if crate::lib::string::eq(payload.type_url.p(), other_payload.type_url.p()) {
                    if ne(payload.payload.p(), other_payload.payload.p()) {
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
        &self,
        new_message: optional_ref,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> Ptr<Self> {
        // Optimization: no need to create a clone if we already have a refcount of 1.
        if self.ref_.load(MEMORY_ORDER_ACQUIRE) == 1
            && !new_message.has_value()
            && include_payloads
            && include_source_locations
        {
            // All StatusRep instances are heap allocated and mutable, therefore this
            // const_cast will never cast away const from a stack instance.
            //
            // clone_and_unref is the only method that doesn't involve an external cast to
            // get a mutable StatusRep* from the uintptr_t rep stored in Status.
            return self.p();
        }
        rt::scoped!(unique_ptr<Payloads, default_delete<Payloads>>, payloads = unique_ptr::<Payloads, default_delete<Payloads>>::new());
        if include_payloads && self.payloads.to_bool() {
            payloads.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_payloads(self.payloads.deref())).0));
        }
        let new_rep = rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            Self::new(self.code, new_message.value_or(self.message.p()), unique_ptr::new_move(payloads.p())),
        );
        if include_source_locations {
            new_rep.source_locations.assign_inlined_vector(self.source_locations.p());
        }
        new_rep
    }

    pub unsafe fn clone_and_unref(&self) -> Ptr<Self> {
        self.clone_and_unref_with_new_message(optional_ref::new(NULLOPT), true, true)
    }

    /// Same as Clone(), but also removes a reference to `this`. `this` is not safe
    /// to be used after calling as it may have been deleted.
    pub unsafe fn clone_and_unref_with_new_message(
        &self,
        new_message: optional_ref,
        include_payloads: bool,
        include_source_locations: bool,
    ) -> Ptr<Self> {
        let new_rep = self.clone(
            new_message,
            /* include_payloads= */ include_payloads,
            /* include_source_locations= */ include_source_locations,
        );
        if new_rep != self.p() {
            self.unref();
        }
        new_rep
    }
}

/// Convert canonical code to a value known to this binary.
pub unsafe fn map_to_local_code(value: i32) -> StatusCode {
    let code = value;
    match code {
        status_code::OK
        | status_code::CANCELLED
        | status_code::UNKNOWN
        | status_code::INVALID_ARGUMENT
        | status_code::DEADLINE_EXCEEDED
        | status_code::NOT_FOUND
        | status_code::ALREADY_EXISTS
        | status_code::PERMISSION_DENIED
        | status_code::RESOURCE_EXHAUSTED
        | status_code::FAILED_PRECONDITION
        | status_code::ABORTED
        | status_code::OUT_OF_RANGE
        | status_code::UNIMPLEMENTED
        | status_code::INTERNAL
        | status_code::UNAVAILABLE
        | status_code::DATA_LOSS
        | status_code::UNAUTHENTICATED => code,
        _ => status_code::UNKNOWN,
    }
}

pub unsafe fn make_check_fail_string(status: Ptr<Status>, prefix: Ptr<i8>) -> Ptr<i8> {
    // There's no need to free this string since the process is crashing.
    let p = rt::operator_new(size_of::<string>()).cast::<string>();
    let mut t = AlphaNum::new(prefix);
    let mut t_3 = AlphaNum::new(c" (".p());
    rt::object!(string, t_2 = status.to_string(status_to_string_mode::WITH_EVERYTHING));
    let mut t_4 = AlphaNum::from_string(t_2);
    let mut t_5 = AlphaNum::new(c")".p());
    str_cat_with_alpha_num_and_alpha_num(p.raw(), t.p().raw(), t_3.p().raw(), t_4.p().raw(), t_5.p().raw());
    ignore_leak(p).c_str()
}
