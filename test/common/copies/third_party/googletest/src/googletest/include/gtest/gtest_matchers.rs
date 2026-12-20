// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-matchers.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    ComparisonBase, EqMatcher, MATCHER_STRING_BASIC_STRING_VTABLE, MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE,
    MATCHER_STRING_VIEW_VTABLE, MatchResultListener, MatcherBase, MatcherBaseBuffer, MatcherBaseVTable,
    MatcherBaseValuePolicyEqMatcher, MatcherBaseVtable, MatcherDescriberInterface, MatcherStringBasicString,
    MatcherStringView, MatcherStringViewBasicStringView, SharedPayload, SharedPayloadBase,
};

impl MatchResultListener {
    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn shl_string(this: *mut Self, x: *const string) -> *mut Self {
        if !(*this).stream.is_null() {
            print_string((*this).stream, x);
        }
        this
    }
}

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn destroy_with_shared_string_eq_matcher(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl MatcherBase<*const string, string> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const string>),
            _of: PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        (*other).vtable = ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn match_and_explain_impl_string_string(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::match_and_explain::<string, _>(
            MatcherBaseValuePolicyEqMatcher::<*const string, EqMatcher<string>>::get(m)
                as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<*const string, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<*const string, string>,
            0,
        >(m)
    }
}

impl MatcherBase<*const string_view, string_view> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const string_view>),
            _of: PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(this: *mut Self, m: *mut EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE);
        (*this).vtable = ptr::null();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const string_view>);
        // NOLINT
        Self::init_eq_matcher::<EqMatcher<string>, _, string>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_string_view(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_string(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_base::<
            MatcherBaseValuePolicyEqMatcher<*const string_view, EqMatcher<string>>,
            string,
        >(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_string_view(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_view(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<*const string_view, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<*const string_view, string_view>,
            0,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const string_view, string_view> {
        V_TABLE_STRING_VIEW.p()
    }
}

impl MatcherBase<string> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<string>),
            _of: PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(this: *mut Self, m: *mut EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE);
        (*this).vtable = ptr::null();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<string>);
        // NOLINT
        Self::init_eq_matcher::<EqMatcher<string>, _, string>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_string_basic_string(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_basic_string(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::match_and_explain::<string, _>(
            MatcherBaseValuePolicyEqMatcher::<string, EqMatcher<string>>::get(m) as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<string, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<string>,
            0,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<string> { V_TABLE_STRING_BASIC_STRING.p() }
}

impl MatcherBase<string_view> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<string_view>),
            _of: PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(this: *mut Self, m: *mut EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        (*this).vtable = ptr::null();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<string_view>);
        // NOLINT
        Self::init_eq_matcher::<EqMatcher<string>, _, string>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_string_view_basic_string_view(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_string(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_base::<
            MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>,
            string,
        >(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_string_view(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_view(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<string_view>,
            0,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<string_view> {
        V_TABLE_STRING_VIEW_BASIC_STRING_VIEW.p()
    }
}

pub static V_TABLE_STRING_VIEW: rt::Const<MatcherBaseVTable<*const string_view, string_view>> =
    rt::Const::new(MatcherBaseVTable::<*const string_view, string_view> {
        match_and_explain: Some(MatcherBase::<*const string_view, string_view>::match_and_explain_impl_plain_string),
        describe: Some(MatcherBase::<*const string_view, string_view>::describe_impl_by_pointer_string_view),
        get_describer: Some(MatcherBase::<*const string_view, string_view>::get_describer_impl_by_pointer_string_view),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: PhantomData,
    });

pub static V_TABLE_STRING_VIEW_BASIC_STRING_VIEW: rt::Const<MatcherBaseVTable<string_view>> =
    rt::Const::new(MatcherBaseVTable::<string_view, string_view> {
        match_and_explain: Some(<MatcherBase<string_view>>::match_and_explain_impl_plain_string),
        describe: Some(<MatcherBase<string_view>>::describe_impl_by_pointer_string_view),
        get_describer: Some(<MatcherBase<string_view>>::get_describer_impl_by_pointer_string_view),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: PhantomData,
    });

pub static V_TABLE_STRING: rt::Const<MatcherBaseVTable<*const string, string>> =
    rt::Const::new(MatcherBaseVTable::<*const string, string> {
        match_and_explain: Some(MatcherBase::<*const string, string>::match_and_explain_impl_string_string),
        describe: Some(MatcherBase::<*const string, string>::describe_impl_by_pointer_string_eq_matcher),
        get_describer: Some(MatcherBase::<*const string, string>::get_describer_impl_by_pointer_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: PhantomData,
    });

pub static V_TABLE_STRING_BASIC_STRING: rt::Const<MatcherBaseVTable<string>> =
    rt::Const::new(MatcherBaseVTable::<string, string> {
        match_and_explain: Some(<MatcherBase<string>>::match_and_explain_impl_string_basic_string),
        describe: Some(<MatcherBase<string>>::describe_impl_by_pointer_string_eq_matcher),
        get_describer: Some(<MatcherBase<string>>::get_describer_impl_by_pointer_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: PhantomData,
    });

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
pub static MATCHER_BASE_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const string, string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<*const string, string> {
            destroy: MatcherBase::<*const string, string>::destroy_string,
            delete: |p0| unsafe {
                MatcherBase::<*const string, string>::destroy_string(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const string, string>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const string, string>::describe_negation_to_by_pointer,
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VIEW_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const string_view, string_view>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherBaseVtable::<*const string_view, string_view> {
        destroy: MatcherBase::<*const string_view, string_view>::destroy_string_view,
        delete: |p0| unsafe {
            MatcherBase::<*const string_view, string_view>::destroy_string_view(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const string_view, string_view>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const string_view, string_view>::describe_negation_to_by_pointer,
        _of: PhantomData,
    },
},));

pub static MATCHER_BASE_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<string, string> {
            destroy: <MatcherBase<string>>::destroy_string_basic_string,
            delete: |p0| unsafe {
                <MatcherBase<string>>::destroy_string_basic_string(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<string>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<string>>::describe_negation_to_by_pointer,
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<string_view>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<string_view, string_view> {
            destroy: <MatcherBase<string_view>>::destroy_string_view_basic_string_view,
            delete: |p0| unsafe {
                <MatcherBase<string_view>>::destroy_string_view_basic_string_view(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<string_view>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<string_view>>::describe_negation_to_by_pointer,
            _of: PhantomData,
        },
    },));

impl MatcherStringBasicString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<string>) {
        <MatcherBase<string>>::construct_from_value(this as *mut MatcherBase<string>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_BASIC_STRING_VTABLE);
    }
}

impl MatcherStringView {
    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<string>) {
        MatcherBase::<*const string_view, string_view>::construct_from_value(
            this as *mut MatcherBase<*const string_view, string_view>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_VTABLE);
    }
}

impl MatcherStringViewBasicStringView {
    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<string>) {
        <MatcherBase<string_view>>::construct_from_value(this as *mut MatcherBase<string_view>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
    }
}

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self { Self { rhs: string::new_move(&raw mut (*other).rhs) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).rhs); }

    #[inline]
    pub unsafe fn from_string(rhs: *const string) -> Self { Self { rhs: string::new_copy(rhs) } }

    #[inline]
    pub unsafe fn describe_to_string(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<string>::desc()), c" ".as_ptr());
        universal_print_string(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_string(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<string>::negated_desc()), c" ".as_ptr());
        universal_print_string(&raw const (*this).rhs, os);
    }
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { base: ComparisonBase::<string>::new_move(other as *mut ComparisonBase<string>) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ComparisonBase::<string>::destroy(this as *mut ComparisonBase<string>); }

    #[inline]
    pub unsafe fn from_string(rhs: *const string) -> Self { Self { base: ComparisonBase::<string>::from_string(rhs) } }
}

impl rt::Destroy for EqMatcher<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqMatcher<string>) { EqMatcher::<string>::destroy(this) }
}

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn eq(ret: *mut EqMatcher<string>, x: *mut string) { *ret = EqMatcher::<string>::from_string(x); }
