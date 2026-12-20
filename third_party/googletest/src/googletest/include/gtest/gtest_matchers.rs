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

use crate::lib::__atomic::atomic::{__atomic_base_i32_1, atomic_i32};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::lib::__functional::operations::equal_to;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::common::copies::lib::tuple::{
    get_0_5466, get_0_5d6f, get_0_7900, get_0_f89d, make_tuple_36b8, make_tuple_4bc2, make_tuple_c96f, make_tuple_fecf,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, op_shl};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrint_string, UniversalPrinter_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTEST_FATAL, GTestLog, RE};
use crate::third_party::googletest::src::googletest::src::gtest::IsTrue;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__memory::shared_ptr::shared_ptr_const_RE;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MakePolymorphicMatcher_MatchesRegexMatcher, MatcherInterface_string_ref, PolymorphicMatcher_MatchesRegexMatcher,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchResultListener_vtable {
    pub destroy: unsafe fn(*mut MatchResultListener),
    pub delete: unsafe fn(*mut MatchResultListener),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchResultListener {
    pub vptr: *const rt::Table,
    pub stream_: *mut ostream,
}

pub static MatchResultListener_VTABLE: rt::Const<(rt::VTable<MatchResultListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchResultListener_vtable {
            destroy: MatchResultListener::dtor,
            delete: |p0| unsafe {
                MatchResultListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl MatchResultListener {
    // Creates a listener object with the given underlying ostream.  The
    // listener does not own the ostream, and does not dereference it
    // in the constructor or destructor.
    #[inline]
    pub unsafe fn new(os: *mut ostream) -> Self {
        Self { vptr: &raw const MatchResultListener_VTABLE.0.0.slots as *const rt::Table, stream_: os }
    }

    // Streams x to the underlying ostream; does nothing if the ostream
    // is NULL.
    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_c8f4a(this: *mut Self, x: *const [i8; 10]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_1f5af(this: *mut Self, x: *const [i8; 11]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_3b1f0(this: *mut Self, x: *const [i8; 13]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_ebd77(this: *mut Self, x: *const [i8; 25]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_450f9(this: *mut Self, x: *const [i8; 2]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_a9fe8(this: *mut Self, x: *const [i8; 30]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_75504(this: *mut Self, x: *const [i8; 3]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_68e39(this: *mut Self, x: *const [i8; 5]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_36615(this: *mut Self, x: *const [i8; 65]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_84_5bf54(this: *mut Self, x: *const [i8; 89]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, x: *const *const i8) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, x: *const string) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_i8_char_traits_i8_allocator_i8((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_Message(this: *mut Self, x: *const Message) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_usize(this: *mut Self, x: *const usize) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_usize((*this).stream_, *x);
        }
        this
    }

    // Returns the underlying ostream.
    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut ostream { (*this).stream_ }

    // Returns true if and only if the listener is interested in an explanation
    // of the match result.  A matcher's MatchAndExplain() method can use
    // this information to avoid generating the explanation when no one
    // intends to hear it.
    #[inline]
    pub unsafe fn IsInterested(this: *const Self) -> bool { !(*this).stream_.is_null() }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// An instance of a subclass of this knows how to describe itself as a
// matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterface_vtable {
    pub destroy: unsafe fn(*mut MatcherDescriberInterface),
    pub delete: unsafe fn(*mut MatcherDescriberInterface),
    pub DescribeTo: unsafe fn(*const MatcherDescriberInterface, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherDescriberInterface, *mut ostream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterface {
    pub vptr: *const rt::Table,
}

pub static MatcherDescriberInterface_VTABLE: rt::Const<(rt::VTable<MatcherDescriberInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherDescriberInterface_vtable {
            destroy: MatcherDescriberInterface::dtor,
            delete: |p0| unsafe {
                MatcherDescriberInterface::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: MatcherDescriberInterface::DescribeNegationTo,
        },
    },));

impl MatcherDescriberInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const MatcherDescriberInterface_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // Describes the negation of this matcher to an ostream.  For
    // example, if the description of this matcher is "is greater than
    // 7", the negated description could be "is not greater than 7".
    // You are not required to override this when implementing
    // MatcherInterface, but it is highly advised so that your matcher
    // can produce good error messages.
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"not (".as_ptr());
        ((**(this as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this, os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

// A match result listener that ignores the explanation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListener {
    pub base: MatchResultListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListener_vtable {
    pub destroy: unsafe fn(*mut DummyMatchResultListener),
    pub delete: unsafe fn(*mut DummyMatchResultListener),
}

impl rt::Destroy for DummyMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut DummyMatchResultListener) { DummyMatchResultListener::dtor(this) }
}

pub static DummyMatchResultListener_VTABLE: rt::Const<(rt::VTable<DummyMatchResultListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummyMatchResultListener_vtable {
            destroy: DummyMatchResultListener::dtor,
            delete: |p0| unsafe {
                DummyMatchResultListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl DummyMatchResultListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatchResultListener::dtor(this as *mut MatchResultListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatchResultListener::new(std::ptr::null_mut::<ostream>()) };
        this.base.vptr = &raw const DummyMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayloadBase {
    pub ref_: atomic_i32,
}

impl SharedPayloadBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: atomic_i32::new_i32(1) } }

    #[inline]
    pub unsafe fn Ref(this: *mut Self) {
        __atomic_base_i32_1::fetch_add(&raw mut (*this).ref_.base, 1, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Unref(this: *mut Self) -> bool {
        __atomic_base_i32_1::fetch_sub(&raw mut (*this).ref_.base, 1, memory_order_acq_rel) == 1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayload_EqMatcher_string {
    pub base: SharedPayloadBase,
    pub value: EqMatcher_string,
}

impl SharedPayload_EqMatcher_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EqMatcher_string::dtor(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_ref_1f939(this: *mut Self, v: *mut EqMatcher_string) {
        *(this as *mut SharedPayloadBase) = SharedPayloadBase::new();
        EqMatcher_string::internal_ctor_EqMatcher_string_ref_610a6(&raw mut (*this).value, v);
    }

    #[inline]
    pub unsafe fn Destroy(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::dtor(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

// An internal class for implementing Matcher<T>, which will derive
// from it.  We put functionalities common to all Matcher<T>
// specializations here to avoid code duplication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_ref {
    pub base: MatcherDescriberInterface,
    pub vtable_: *const MatcherBase_string_ref_VTable,
    pub buffer_: MatcherBase_string_ref_Buffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_ref_vtable {
    pub destroy: unsafe fn(*mut MatcherBase_string_ref),
    pub delete: unsafe fn(*mut MatcherBase_string_ref),
    pub DescribeTo: unsafe fn(*const MatcherBase_string_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherBase_string_ref, *mut ostream),
}

pub static MatcherBase_string_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_string_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_string_ref_vtable {
            destroy: MatcherBase_string_ref::dtor,
            delete: |p0| unsafe {
                MatcherBase_string_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_string_ref::DescribeTo,
            DescribeNegationTo: MatcherBase_string_ref::DescribeNegationTo,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_ref {
    pub base: MatcherDescriberInterface,
    pub vtable_: *const MatcherBase_string_view_ref_VTable,
    pub buffer_: MatcherBase_string_view_ref_Buffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_ref_vtable {
    pub destroy: unsafe fn(*mut MatcherBase_string_view_ref),
    pub delete: unsafe fn(*mut MatcherBase_string_view_ref),
    pub DescribeTo: unsafe fn(*const MatcherBase_string_view_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherBase_string_view_ref, *mut ostream),
}

pub static MatcherBase_string_view_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_string_view_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_string_view_ref_vtable {
            destroy: MatcherBase_string_view_ref::dtor,
            delete: |p0| unsafe {
                MatcherBase_string_view_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_string_view_ref::DescribeTo,
            DescribeNegationTo: MatcherBase_string_view_ref::DescribeNegationTo,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string {
    pub base: MatcherDescriberInterface,
    pub vtable_: *const MatcherBase_string_VTable,
    pub buffer_: MatcherBase_string_Buffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_vtable {
    pub destroy: unsafe fn(*mut MatcherBase_string),
    pub delete: unsafe fn(*mut MatcherBase_string),
    pub DescribeTo: unsafe fn(*const MatcherBase_string, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherBase_string, *mut ostream),
}

pub static MatcherBase_string_VTABLE: rt::Const<(rt::VTable<MatcherBase_string_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_string_vtable {
            destroy: MatcherBase_string::dtor,
            delete: |p0| unsafe {
                MatcherBase_string::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_string::DescribeTo,
            DescribeNegationTo: MatcherBase_string::DescribeNegationTo,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view {
    pub base: MatcherDescriberInterface,
    pub vtable_: *const MatcherBase_string_view_VTable,
    pub buffer_: MatcherBase_string_view_Buffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_vtable {
    pub destroy: unsafe fn(*mut MatcherBase_string_view),
    pub delete: unsafe fn(*mut MatcherBase_string_view),
    pub DescribeTo: unsafe fn(*const MatcherBase_string_view, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherBase_string_view, *mut ostream),
}

pub static MatcherBase_string_view_VTABLE: rt::Const<(rt::VTable<MatcherBase_string_view_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_string_view_vtable {
            destroy: MatcherBase_string_view::dtor,
            delete: |p0| unsafe {
                MatcherBase_string_view::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_string_view::DescribeTo,
            DescribeNegationTo: MatcherBase_string_view::DescribeNegationTo,
        },
    },));

impl MatcherBase_string_ref {
    // Returns true if and only if the matcher matches x; also explains the
    // match result to 'listener'.
    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, x: *const string, listener: *mut MatchResultListener) -> bool {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    228,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).match_and_explain)(this, x, listener)
    }

    // Returns true if and only if this matcher matches x.
    #[inline]
    pub unsafe fn Matches(this: *const Self, x: *const string) -> bool {
        let mut dummy = DummyMatchResultListener::new();
        let _dummy = rt::guard(&raw mut dummy);
        Self::MatchAndExplain(this, x, &raw mut dummy as *mut MatchResultListener)
    }

    // Describes this matcher to an ostream.
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }
}

impl MatcherBase_string_ref {
    // Describes the negation of this matcher to an ostream.
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                )
            };
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_string_ref_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_string_ref_Buffer),
        };
        this.base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_string_view_ref_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_string_view_ref_Buffer),
        };
        this.base.vptr = &raw const MatcherBase_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_string_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_string_Buffer),
        };
        this.base.vptr = &raw const MatcherBase_string_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_string_view_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_string_view_Buffer),
        };
        this.base.vptr = &raw const MatcherBase_string_view_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_string_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_string_ref_Buffer);
        Self::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_string_view_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_string_view_ref_Buffer);
        Self::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_string_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_string_Buffer);
        Self::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_view_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_string_view_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_string_view_Buffer);
        Self::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn internal_new_MatcherBase_string_ref_ref_fccf0(other: *mut Self) -> Self {
        let mut this =
            Self { base: MatcherDescriberInterface::new(), vtable_: (*other).vtable_, buffer_: (*other).buffer_ };
        this.base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_string_ref_VTable>();
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Destroy(this);
        (*this).vtable_ = (*other).vtable_;
        (*this).buffer_ = (*other).buffer_;
        (*other).vtable_ = std::ptr::null::<MatcherBase_string_ref_VTable>();
        this
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Destroy(this);
        (*this).vtable_ = (*other).vtable_;
        (*this).buffer_ = (*other).buffer_;
        (*other).vtable_ = std::ptr::null::<MatcherBase_string_view_ref_VTable>();
        this
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Destroy(this);
        (*this).vtable_ = (*other).vtable_;
        (*this).buffer_ = (*other).buffer_;
        (*other).vtable_ = std::ptr::null::<MatcherBase_string_VTable>();
        this
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Destroy(this);
        (*this).vtable_ = (*other).vtable_;
        (*this).buffer_ = (*other).buffer_;
        (*other).vtable_ = std::ptr::null::<MatcherBase_string_view_VTable>();
        this
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_view_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_ref_VTable {
    pub match_and_explain:
        Option<unsafe fn(*const MatcherBase_string_ref, *const string, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase_string_ref, *mut ostream, bool)>,
    // Returns the captured object if it implements the interface, otherwise
    // returns the MatcherBase itself.
    pub get_describer: Option<unsafe fn(*const MatcherBase_string_ref) -> *const MatcherDescriberInterface>,
    // Called on shared instances when the reference count reaches 0.
    pub shared_destroy: Option<unsafe fn(*mut SharedPayloadBase)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_ref_VTable {
    pub match_and_explain:
        Option<unsafe fn(*const MatcherBase_string_view_ref, *const string_view, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase_string_view_ref, *mut ostream, bool)>,
    // Returns the captured object if it implements the interface, otherwise
    // returns the MatcherBase itself.
    pub get_describer: Option<unsafe fn(*const MatcherBase_string_view_ref) -> *const MatcherDescriberInterface>,
    // Called on shared instances when the reference count reaches 0.
    pub shared_destroy: Option<unsafe fn(*mut SharedPayloadBase)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_VTable {
    pub match_and_explain:
        Option<unsafe fn(*const MatcherBase_string, *const string, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase_string, *mut ostream, bool)>,
    // Returns the captured object if it implements the interface, otherwise
    // returns the MatcherBase itself.
    pub get_describer: Option<unsafe fn(*const MatcherBase_string) -> *const MatcherDescriberInterface>,
    // Called on shared instances when the reference count reaches 0.
    pub shared_destroy: Option<unsafe fn(*mut SharedPayloadBase)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_VTable {
    pub match_and_explain:
        Option<unsafe fn(*const MatcherBase_string_view, *const string_view, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase_string_view, *mut ostream, bool)>,
    // Returns the captured object if it implements the interface, otherwise
    // returns the MatcherBase itself.
    pub get_describer: Option<unsafe fn(*const MatcherBase_string_view) -> *const MatcherDescriberInterface>,
    // Called on shared instances when the reference count reaches 0.
    pub shared_destroy: Option<unsafe fn(*mut SharedPayloadBase)>,
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        !(*this).vtable_.is_null() && !(*(*this).vtable_).shared_destroy.is_none()
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        !(*this).vtable_.is_null() && !(*(*this).vtable_).shared_destroy.is_none()
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        !(*this).vtable_.is_null() && !(*(*this).vtable_).shared_destroy.is_none()
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        !(*this).vtable_.is_null() && !(*(*this).vtable_).shared_destroy.is_none()
    }
}

impl MatcherBase_string_ref {
    // If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase_EqMatcher_string_string_equal_to::MatchAndExplain_string(
            MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get(m)
                as *const ComparisonBase_EqMatcher_string_string_equal_to,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(
        m: *const Self,
        value: string_view,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase_EqMatcher_string_string_equal_to::MatchAndExplain_string_view(
            MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get(m)
                as *const ComparisonBase_EqMatcher_string_string_equal_to,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(p0, *p1, p2)
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase_EqMatcher_string_string_equal_to::MatchAndExplain_string(
            MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get(m)
                as *const ComparisonBase_EqMatcher_string_string_equal_to,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(
        m: *const Self,
        value: string_view,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase_EqMatcher_string_string_equal_to::MatchAndExplain_string_view(
            MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get(m)
                as *const ComparisonBase_EqMatcher_string_string_equal_to,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(p0, *p1, p2)
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeNegationTo(
                MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        } else {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeTo(
                MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        }
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeNegationTo(
                MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        } else {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeTo(
                MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        }
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeNegationTo(
                MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        } else {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeTo(
                MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        }
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeNegationTo(
                MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        } else {
            ComparisonBase_EqMatcher_string_string_equal_to::DescribeTo(
                MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get(m)
                    as *const ComparisonBase_EqMatcher_string_string_equal_to,
                os,
            );
        }
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_7900(&mut make_tuple_4bc2(m, MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get(m)))
            as *const MatcherDescriberInterface
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_f89d(&mut make_tuple_fecf(m, MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get(m)))
            as *const MatcherDescriberInterface
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5466(&mut make_tuple_c96f(m, MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get(m)))
            as *const MatcherDescriberInterface
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5d6f(&mut make_tuple_36b8(m, MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get(m)))
            as *const MatcherDescriberInterface
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_string_0(this: *mut Self) -> *const MatcherBase_string_ref_VTable {
        MatcherBase_string_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_string_0(
        this: *mut Self,
    ) -> *const MatcherBase_string_view_ref_VTable {
        MatcherBase_string_view_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_string_0(this: *mut Self) -> *const MatcherBase_string_VTable {
        MatcherBase_string_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_string_0(this: *mut Self) -> *const MatcherBase_string_view_VTable {
        MatcherBase_string_view_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }
}

pub static MatcherBase_string_view_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<
    MatcherBase_string_view_ref_VTable,
> = rt::Const::new(MatcherBase_string_view_ref_VTable {
    match_and_explain: Some(MatcherBase_string_view_ref::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain),
    describe: Some(MatcherBase_string_view_ref::DescribeImpl_ValuePolicy_EqMatcher_string_0),
    get_describer: Some(MatcherBase_string_view_ref::GetDescriberImpl_ValuePolicy_EqMatcher_string_0),
    shared_destroy: Some(SharedPayload_EqMatcher_string::Destroy),
});

pub static MatcherBase_string_view_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<
    MatcherBase_string_view_VTable,
> = rt::Const::new(MatcherBase_string_view_VTable {
    match_and_explain: Some(MatcherBase_string_view::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain),
    describe: Some(MatcherBase_string_view::DescribeImpl_ValuePolicy_EqMatcher_string_0),
    get_describer: Some(MatcherBase_string_view::GetDescriberImpl_ValuePolicy_EqMatcher_string_0),
    shared_destroy: Some(SharedPayload_EqMatcher_string::Destroy),
});

pub static MatcherBase_string_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<
    MatcherBase_string_ref_VTable,
> = rt::Const::new(MatcherBase_string_ref_VTable {
    match_and_explain: Some(MatcherBase_string_ref::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0),
    describe: Some(MatcherBase_string_ref::DescribeImpl_ValuePolicy_EqMatcher_string_0),
    get_describer: Some(MatcherBase_string_ref::GetDescriberImpl_ValuePolicy_EqMatcher_string_0),
    shared_destroy: Some(SharedPayload_EqMatcher_string::Destroy),
});

pub static MatcherBase_string_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<MatcherBase_string_VTable> =
    rt::Const::new(MatcherBase_string_VTable {
        match_and_explain: Some(MatcherBase_string::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0),
        describe: Some(MatcherBase_string::DescribeImpl_ValuePolicy_EqMatcher_string_0),
        get_describer: Some(MatcherBase_string::GetDescriberImpl_ValuePolicy_EqMatcher_string_0),
        shared_destroy: Some(SharedPayload_EqMatcher_string::Destroy),
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_ref_Buffer {
    // Add some types to give Buffer some common alignment/size use cases.
    pub ptr: *mut rt::c_void,
}

impl MatcherBase_string_ref_Buffer {
    #[inline(always)]
    pub unsafe fn d(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn i(&self) -> *mut isize { &raw const *self as *mut isize }

    // And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> *mut *mut SharedPayloadBase { &raw const *self as *mut *mut SharedPayloadBase }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_ref_Buffer {
    // Add some types to give Buffer some common alignment/size use cases.
    pub ptr: *mut rt::c_void,
}

impl MatcherBase_string_view_ref_Buffer {
    #[inline(always)]
    pub unsafe fn d(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn i(&self) -> *mut isize { &raw const *self as *mut isize }

    // And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> *mut *mut SharedPayloadBase { &raw const *self as *mut *mut SharedPayloadBase }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_Buffer {
    // Add some types to give Buffer some common alignment/size use cases.
    pub ptr: *mut rt::c_void,
}

impl MatcherBase_string_Buffer {
    #[inline(always)]
    pub unsafe fn d(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn i(&self) -> *mut isize { &raw const *self as *mut isize }

    // And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> *mut *mut SharedPayloadBase { &raw const *self as *mut *mut SharedPayloadBase }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_Buffer {
    // Add some types to give Buffer some common alignment/size use cases.
    pub ptr: *mut rt::c_void,
}

impl MatcherBase_string_view_Buffer {
    #[inline(always)]
    pub unsafe fn d(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn i(&self) -> *mut isize { &raw const *self as *mut isize }

    // And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> *mut *mut SharedPayloadBase { &raw const *self as *mut *mut SharedPayloadBase }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::IsShared(this) && SharedPayloadBase::Unref(*(*this).buffer_.shared()) {
            rt::known((*(*this).vtable_).shared_destroy)(*(*this).buffer_.shared());
        }
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::IsShared(this) && SharedPayloadBase::Unref(*(*this).buffer_.shared()) {
            rt::known((*(*this).vtable_).shared_destroy)(*(*this).buffer_.shared());
        }
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::IsShared(this) && SharedPayloadBase::Unref(*(*this).buffer_.shared()) {
            rt::known((*(*this).vtable_).shared_destroy)(*(*this).buffer_.shared());
        }
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::IsShared(this) && SharedPayloadBase::Unref(*(*this).buffer_.shared()) {
            rt::known((*(*this).vtable_).shared_destroy)(*(*this).buffer_.shared());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_ValuePolicy_EqMatcher_string_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_string_view_ValuePolicy_EqMatcher_string_0 {
    pub _empty: u8,
}

impl MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Get(m: *const MatcherBase_string_ref) -> *const EqMatcher_string {
        &raw const (*(*(*m).buffer_.shared() as *mut SharedPayload_EqMatcher_string)).value
    }
}

impl MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Get(m: *const MatcherBase_string_view_ref) -> *const EqMatcher_string {
        &raw const (*(*(*m).buffer_.shared() as *mut SharedPayload_EqMatcher_string)).value
    }
}

impl MatcherBase_string_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Get(m: *const MatcherBase_string) -> *const EqMatcher_string {
        &raw const (*(*(*m).buffer_.shared() as *mut SharedPayload_EqMatcher_string)).value
    }
}

impl MatcherBase_string_view_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Get(m: *const MatcherBase_string_view) -> *const EqMatcher_string {
        &raw const (*(*(*m).buffer_.shared() as *mut SharedPayload_EqMatcher_string)).value
    }
}

impl MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(m: *mut MatcherBase_string_ref, arg: *mut EqMatcher_string) {
        let p_1 = rt::operator_new(size_of::<SharedPayload_EqMatcher_string>()) as *mut SharedPayload_EqMatcher_string;
        SharedPayload_EqMatcher_string::internal_ctor_EqMatcher_string_ref_1f939(p_1, arg);
        *(*m).buffer_.shared() = p_1 as *mut SharedPayloadBase;
    }
}

impl MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(m: *mut MatcherBase_string_view_ref, arg: *mut EqMatcher_string) {
        let p_1 = rt::operator_new(size_of::<SharedPayload_EqMatcher_string>()) as *mut SharedPayload_EqMatcher_string;
        SharedPayload_EqMatcher_string::internal_ctor_EqMatcher_string_ref_1f939(p_1, arg);
        *(*m).buffer_.shared() = p_1 as *mut SharedPayloadBase;
    }
}

impl MatcherBase_string_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(m: *mut MatcherBase_string, arg: *mut EqMatcher_string) {
        let p_1 = rt::operator_new(size_of::<SharedPayload_EqMatcher_string>()) as *mut SharedPayload_EqMatcher_string;
        SharedPayload_EqMatcher_string::internal_ctor_EqMatcher_string_ref_1f939(p_1, arg);
        *(*m).buffer_.shared() = p_1 as *mut SharedPayloadBase;
    }
}

impl MatcherBase_string_view_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(m: *mut MatcherBase_string_view, arg: *mut EqMatcher_string) {
        let p_1 = rt::operator_new(size_of::<SharedPayload_EqMatcher_string>()) as *mut SharedPayload_EqMatcher_string;
        SharedPayload_EqMatcher_string::internal_ctor_EqMatcher_string_ref_1f939(p_1, arg);
        *(*m).buffer_.shared() = p_1 as *mut SharedPayloadBase;
    }
}

impl MatcherBase_string_ref {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(this: *mut Self, m: *mut EqMatcher_string) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_string_0(this);
        MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(this: *mut Self, m: *mut EqMatcher_string) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_string_0(this);
        MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(this: *mut Self, m: *mut EqMatcher_string) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_string_0(this);
        MatcherBase_string_ValuePolicy_EqMatcher_string_0::Init_EqMatcher_string(this, m);
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn Init_EqMatcher_string(this: *mut Self, m: *mut EqMatcher_string) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_string_0(this);
        MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Init_EqMatcher_string(this, m);
    }
}

// The following two specializations allow the user to write str
// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string
// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_ref {
    pub base: MatcherBase_string_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_ref_vtable {
    pub destroy: unsafe fn(*mut Matcher_string_ref),
    pub delete: unsafe fn(*mut Matcher_string_ref),
    pub DescribeTo: unsafe fn(*const Matcher_string_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string_ref, *mut ostream),
}

impl rt::Destroy for Matcher_string_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string_ref) { Matcher_string_ref::dtor(this) }
}

pub static Matcher_string_ref_VTABLE: rt::Const<(rt::VTable<Matcher_string_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_string_ref_vtable {
            destroy: Matcher_string_ref::dtor,
            delete: |p0| unsafe {
                Matcher_string_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe { MatcherBase_string_ref::DescribeTo(p0 as *const MatcherBase_string_ref, p1) },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_string_ref::DescribeNegationTo(p0 as *const MatcherBase_string_ref, p1)
            },
        },
    },));

impl Matcher_string_ref {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn testing_new_Matcher_string_ref_ref_7dc6c(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase_string_ref::internal_new_MatcherBase_string_ref_ref_c4f4f(
                p1 as *const MatcherBase_string_ref,
            ),
        };
        this.base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_string_ref_ref_f8801(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase_string_ref::internal_new_MatcherBase_string_ref_ref_fccf0(
                p1 as *mut MatcherBase_string_ref,
            ),
        };
        this.base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase_string_ref::op_assign(this as *mut MatcherBase_string_ref, p1 as *mut MatcherBase_string_ref);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherBase_string_ref::dtor(this as *mut MatcherBase_string_ref); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_MatcherInterface_string_ref_ptr(this: *mut Self, impl_: *const MatcherInterface_string_ref) {
        MatcherBase_string_ref::ctor_string_ref(this as *mut MatcherBase_string_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        MatcherBase_string_ref::ctor_EqMatcher_string_void(this as *mut MatcherBase_string_ref, m);
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string {
    pub base: MatcherBase_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_vtable {
    pub destroy: unsafe fn(*mut Matcher_string),
    pub delete: unsafe fn(*mut Matcher_string),
    pub DescribeTo: unsafe fn(*const Matcher_string, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string, *mut ostream),
}

impl rt::Destroy for Matcher_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string) { Matcher_string::dtor(this) }
}

pub static Matcher_string_VTABLE: rt::Const<(rt::VTable<Matcher_string_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_string_vtable {
        destroy: Matcher_string::dtor,
        delete: |p0| unsafe {
            Matcher_string::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe { MatcherBase_string::DescribeTo(p0 as *const MatcherBase_string, p1) },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase_string::DescribeNegationTo(p0 as *const MatcherBase_string, p1)
        },
    },
},));

impl Matcher_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase_string::op_assign(this as *mut MatcherBase_string, p1 as *mut MatcherBase_string);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherBase_string::dtor(this as *mut MatcherBase_string); }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        MatcherBase_string::ctor_EqMatcher_string_void(this as *mut MatcherBase_string, m);
        (*this).base.base.vptr = &raw const Matcher_string_VTABLE.0.0.slots as *const rt::Table;
    }
}

// The following two specializations allow the user to write str
// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string_view
// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view_ref {
    pub base: MatcherBase_string_view_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view_ref_vtable {
    pub destroy: unsafe fn(*mut Matcher_string_view_ref),
    pub delete: unsafe fn(*mut Matcher_string_view_ref),
    pub DescribeTo: unsafe fn(*const Matcher_string_view_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string_view_ref, *mut ostream),
}

impl rt::Destroy for Matcher_string_view_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string_view_ref) { Matcher_string_view_ref::dtor(this) }
}

pub static Matcher_string_view_ref_VTABLE: rt::Const<(rt::VTable<Matcher_string_view_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_string_view_ref_vtable {
            destroy: Matcher_string_view_ref::dtor,
            delete: |p0| unsafe {
                Matcher_string_view_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_string_view_ref::DescribeTo(p0 as *const MatcherBase_string_view_ref, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_string_view_ref::DescribeNegationTo(p0 as *const MatcherBase_string_view_ref, p1)
            },
        },
    },));

impl Matcher_string_view_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase_string_view_ref::op_assign(
            this as *mut MatcherBase_string_view_ref,
            p1 as *mut MatcherBase_string_view_ref,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherBase_string_view_ref::dtor(this as *mut MatcherBase_string_view_ref); }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        MatcherBase_string_view_ref::ctor_EqMatcher_string_void(this as *mut MatcherBase_string_view_ref, m);
        (*this).base.base.vptr = &raw const Matcher_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view {
    pub base: MatcherBase_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view_vtable {
    pub destroy: unsafe fn(*mut Matcher_string_view),
    pub delete: unsafe fn(*mut Matcher_string_view),
    pub DescribeTo: unsafe fn(*const Matcher_string_view, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string_view, *mut ostream),
}

impl rt::Destroy for Matcher_string_view {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string_view) { Matcher_string_view::dtor(this) }
}

pub static Matcher_string_view_VTABLE: rt::Const<(rt::VTable<Matcher_string_view_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_string_view_vtable {
            destroy: Matcher_string_view::dtor,
            delete: |p0| unsafe {
                Matcher_string_view::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_string_view::DescribeTo(p0 as *const MatcherBase_string_view, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_string_view::DescribeNegationTo(p0 as *const MatcherBase_string_view, p1)
            },
        },
    },));

impl Matcher_string_view {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase_string_view::op_assign(this as *mut MatcherBase_string_view, p1 as *mut MatcherBase_string_view);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherBase_string_view::dtor(this as *mut MatcherBase_string_view); }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher_string) {
        MatcherBase_string_view::ctor_EqMatcher_string_void(this as *mut MatcherBase_string_view, m);
        (*this).base.base.vptr = &raw const Matcher_string_view_VTABLE.0.0.slots as *const rt::Table;
    }
}

// Implements a matcher that compares a given value with a
// pre-supplied value using one of the ==, <=, <, etc, operators.  The
// two values being compared don't have to have the same type.
//
// The matcher defined here is polymorphic (for example, Eq(5) can be
// used to match an int, a short, a double, etc).  Therefore we use
// a template type conversion operator in the implementation.
//
// The following template definition assumes that the Rhs parameter is
// a "bare" type (i.e. neither 'const T' nor 'T&').
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComparisonBase_EqMatcher_string_string_equal_to {
    pub rhs_: string,
}

impl ComparisonBase_EqMatcher_string_string_equal_to {
    #[inline]
    pub unsafe fn internal_ctor_ComparisonBase_EqMatcher_string_string_equal_to_90def(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).rhs_, &raw mut (*p1).rhs_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).rhs_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, rhs: *const string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).rhs_, rhs);
    }

    #[inline]
    pub unsafe fn MatchAndExplain_string(this: *const Self, lhs: *const string, p2: *mut ostream) -> bool {
        rt::zeroed!(equal_to).call_string_ref_string_ref(lhs, Self::Unwrap_string(&raw const (*this).rhs_))
    }

    #[inline]
    pub unsafe fn MatchAndExplain_string_view(this: *const Self, lhs: string_view, p2: *mut ostream) -> bool {
        rt::zeroed!(equal_to).call_string_view_ref_string_ref(lhs, Self::Unwrap_string(&raw const (*this).rhs_))
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher_string::Desc()), c" ".as_ptr());
        UniversalPrint_string(Self::Unwrap_string(&raw const (*this).rhs_), os);
    }

    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher_string::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_string(Self::Unwrap_string(&raw const (*this).rhs_), os);
    }

    #[inline]
    pub unsafe fn Unwrap_string(v: *const string) -> *const string { v }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqMatcher_string {
    pub base: ComparisonBase_EqMatcher_string_string_equal_to,
}

impl rt::Destroy for EqMatcher_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqMatcher_string) { EqMatcher_string::dtor(this) }
}

impl EqMatcher_string {
    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_ref_610a6(this: *mut Self, p1: *mut Self) {
        ComparisonBase_EqMatcher_string_string_equal_to::internal_ctor_ComparisonBase_EqMatcher_string_string_equal_to_90def(this as *mut ComparisonBase_EqMatcher_string_string_equal_to, p1 as *mut ComparisonBase_EqMatcher_string_string_equal_to);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ComparisonBase_EqMatcher_string_string_equal_to::dtor(
            this as *mut ComparisonBase_EqMatcher_string_string_equal_to,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, rhs: *const string) {
        ComparisonBase_EqMatcher_string_string_equal_to::ctor(
            this as *mut ComparisonBase_EqMatcher_string_string_equal_to,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Desc() -> *const i8 { c"is equal to".as_ptr() }

    #[inline]
    pub unsafe fn NegatedDesc() -> *const i8 { c"isn't equal to".as_ptr() }
}

// Implements polymorphic matchers MatchesRegex(regex) and
// ContainsRegex(regex), which can be used as a Matcher<T> as long as
// T can be converted to a string.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchesRegexMatcher {
    pub regex_: shared_ptr_const_RE,
    pub full_match_: bool,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for MatchesRegexMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchesRegexMatcher) { MatchesRegexMatcher::dtor(this) }
}

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { regex_: shared_ptr_const_RE::new((*p1).regex_), full_match_: (*p1).full_match_ }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_const_RE::dtor(&raw mut (*this).regex_); }

    #[inline]
    pub unsafe fn new_RE_ptr(regex: *const RE, full_match: bool) -> Self {
        Self { regex_: shared_ptr_const_RE::new_const_RE_0(regex), full_match_: full_match }
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                os,
                if (*this).full_match_ { c"matches".as_ptr() } else { c"contains".as_ptr() },
            ),
            c" regular expression ".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), RE::pattern((*this).regex_.op_arrow()), rt::zeroed!(allocator_i8));
            UniversalPrinter_string::Print(t_1.live(), os);
        }
    }

    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"doesn't ".as_ptr()),
                if (*this).full_match_ { c"match".as_ptr() } else { c"contain".as_ptr() },
            ),
            c" regular expression ".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), RE::pattern((*this).regex_.op_arrow()), rt::zeroed!(allocator_i8));
            UniversalPrinter_string::Print(t_1.live(), os);
        }
    }
}

// Matches a string that contains regular expression 'regex'.
// The matcher takes ownership of 'regex'.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ContainsRegex(regex: *const RE) -> PolymorphicMatcher_MatchesRegexMatcher {
    MakePolymorphicMatcher_MatchesRegexMatcher(&rt::scoped(MatchesRegexMatcher::new_RE_ptr(regex, false)).0)
}

// Creates a polymorphic matcher that matches anything equal to x.
// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
// wouldn't compile.
#[inline]
pub unsafe fn Eq_string(ret: *mut EqMatcher_string, x: *mut string) { EqMatcher_string::ctor(ret, x); }
