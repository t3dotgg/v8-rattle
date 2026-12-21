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
use rt::{Place as _, Ptr, Text as _};

impl MatchResultListener {
    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn shl_string(&self, x: Ptr<string>) -> Ptr<Self> {
        if !self.stream.is_null() {
            print_string(self.stream, x);
        }
        self.p()
    }
}

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    pub unsafe fn destroy_plain_string_eq_matcher(p0: *mut SharedPayloadBase) {
        Self::destroy_with_shared::<()>(Ptr::new(p0))
    }
}

impl MatcherBase<Ptr<string>, string> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<string>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: other.vtable,
            buffer: other.buffer,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        other.m().vtable = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy_string(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_string_string(
        p0: *const Self,
        p1: *const string,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>>,
            Ptr<string>,
            string,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_string_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_string(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_string_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<Ptr<string>, string>,
            0,
        >(Ptr::new(p0))
        .raw()
    }
}

impl MatcherBase<Ptr<string_view>, string_view> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Ptr<string_view>>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<string>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<string_view>>);
        // NOLINT
        self.init_eq_matcher::<EqMatcher<string>, _>(m);
    }

    #[inline]
    pub unsafe fn destroy_string_view(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_string_view(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicyEqMatcher<Ptr<string_view>, EqMatcher<string>>,
            _,
            string,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_string_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_string(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_string_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<Ptr<string_view>, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<Ptr<string_view>, string_view>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<string_view>, string_view>> {
        V_TABLE_STRING_VIEW.p()
    }
}

impl MatcherBase<string> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<string>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<string>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<string>);
        // NOLINT
        self.init_eq_matcher::<EqMatcher<string>, _>(m);
    }

    #[inline]
    pub unsafe fn destroy_string_basic_string(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_string_basic_string(
        p0: *const Self,
        p1: *const string,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicyEqMatcher<string, EqMatcher<string>>,
            Ptr<string>,
            string,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_string_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_string(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_string_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<string, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<string>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<string>> { V_TABLE_STRING_BASIC_STRING.p() }
}

impl MatcherBase<string_view> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: Ptr::null(),
            buffer: rt::zeroed!(MatcherBaseBuffer<string_view>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, m: Ptr<EqMatcher<string>>) {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<string_view>);
        // NOLINT
        self.init_eq_matcher::<EqMatcher<string>, _>(m);
    }

    #[inline]
    pub unsafe fn destroy_string_view_basic_string_view(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE));
        self.dispose();
        MatcherDescriberInterface::destroy(self);
    }

    pub unsafe fn match_and_explain_impl_plain_string_view_basic_string_view(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_eq_matcher_value_policy::<
            MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>,
            _,
            string,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn describe_impl_plain_string_eq_matcher(p0: *const Self, p1: *mut ostream, p2: bool) {
        Self::describe_impl_string(Ptr::new(p0), Ptr::new(p1), p2)
    }

    pub unsafe fn get_describer_impl_plain_string_eq_matcher(p0: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>,
            EqMatcher<string>,
            MatcherBase<string_view>,
            0,
        >(Ptr::new(p0))
        .raw()
    }

    #[inline]
    pub unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<string_view>> {
        V_TABLE_STRING_VIEW_BASIC_STRING_VIEW.p()
    }
}

pub static V_TABLE_STRING_VIEW: rt::Const<MatcherBaseVTable<Ptr<string_view>, string_view>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<string_view>, string_view> {
        match_and_explain: Some(MatcherBase::<Ptr<string_view>, string_view>::match_and_explain_impl_plain_string_view),
        describe: Some(MatcherBase::<Ptr<string_view>, string_view>::describe_impl_plain_string_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<string_view>, string_view>::get_describer_impl_plain_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_plain_string_eq_matcher),
        _of: PhantomData,
    });

pub static V_TABLE_STRING_VIEW_BASIC_STRING_VIEW: rt::Const<MatcherBaseVTable<string_view>> =
    rt::Const::new(MatcherBaseVTable::<string_view, string_view> {
        match_and_explain: Some(<MatcherBase<string_view>>::match_and_explain_impl_plain_string_view_basic_string_view),
        describe: Some(<MatcherBase<string_view>>::describe_impl_plain_string_eq_matcher),
        get_describer: Some(<MatcherBase<string_view>>::get_describer_impl_plain_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_plain_string_eq_matcher),
        _of: PhantomData,
    });

pub static V_TABLE_STRING: rt::Const<MatcherBaseVTable<Ptr<string>, string>> =
    rt::Const::new(MatcherBaseVTable::<Ptr<string>, string> {
        match_and_explain: Some(MatcherBase::<Ptr<string>, string>::match_and_explain_impl_plain_string_string),
        describe: Some(MatcherBase::<Ptr<string>, string>::describe_impl_plain_string_eq_matcher),
        get_describer: Some(MatcherBase::<Ptr<string>, string>::get_describer_impl_plain_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_plain_string_eq_matcher),
        _of: PhantomData,
    });

pub static V_TABLE_STRING_BASIC_STRING: rt::Const<MatcherBaseVTable<string>> =
    rt::Const::new(MatcherBaseVTable::<string, string> {
        match_and_explain: Some(<MatcherBase<string>>::match_and_explain_impl_plain_string_basic_string),
        describe: Some(<MatcherBase<string>>::describe_impl_plain_string_eq_matcher),
        get_describer: Some(<MatcherBase<string>>::get_describer_impl_plain_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_plain_string_eq_matcher),
        _of: PhantomData,
    });

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
pub static MATCHER_BASE_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<string>, string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<string>, string> {
            destroy: |p0| unsafe { (*p0).destroy_string() },
            delete: |p0| unsafe {
                (*p0).destroy_string();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Ptr<string_view>, string_view>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<Ptr<string_view>, string_view> {
            destroy: |p0| unsafe { (*p0).destroy_string_view() },
            delete: |p0| unsafe {
                (*p0).destroy_string_view();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<string, string> {
            destroy: |p0| unsafe { (*p0).destroy_string_basic_string() },
            delete: |p0| unsafe {
                (*p0).destroy_string_basic_string();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<string_view>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherBaseVtable::<string_view, string_view> {
            destroy: |p0| unsafe { (*p0).destroy_string_view_basic_string_view() },
            delete: |p0| unsafe {
                (*p0).destroy_string_view_basic_string_view();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

impl MatcherStringBasicString {
    #[inline]
    pub unsafe fn construct(&self, m: Ptr<EqMatcher<string>>) {
        <MatcherBase<string>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_BASIC_STRING_VTABLE));
    }
}

impl MatcherStringView {
    #[inline]
    pub unsafe fn construct(&self, m: Ptr<EqMatcher<string>>) {
        MatcherBase::<Ptr<string_view>, string_view>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_VIEW_VTABLE));
    }
}

impl MatcherStringViewBasicStringView {
    #[inline]
    pub unsafe fn construct(&self, m: Ptr<EqMatcher<string>>) {
        <MatcherBase<string_view>>::construct_from_value(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE));
    }
}

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { rhs: string::new_move(other.rhs.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.rhs.destroy(); }

    #[inline]
    pub unsafe fn from_string(rhs: Ptr<string>) -> Self { Self { rhs: string::new_copy(rhs) } }

    #[inline]
    pub unsafe fn describe_to_string(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<string>::desc()), c" ".p());
        universal_print_string(self.rhs.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_string(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<string>::negated_desc()), c" ".p());
        universal_print_string(self.rhs.p(), os);
    }
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { base: ComparisonBase::<string>::new_move(other.cast()) } }

    #[inline]
    pub unsafe fn destroy(&self) { ComparisonBase::<string>::destroy(self); }

    #[inline]
    pub unsafe fn from_string(rhs: Ptr<string>) -> Self { Self { base: ComparisonBase::<string>::from_string(rhs) } }
}

impl rt::Destroy for EqMatcher<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqMatcher<string>) { EqMatcher::<string>::destroy(&*this) }
}

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn eq(ret: Ptr<EqMatcher<string>>, x: Ptr<string>) { *ret.m() = EqMatcher::<string>::from_string(x); }
