// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-hash-table-helpers-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::src::objects::swiss_hash_table_helpers::{EMPTY, GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill, SENTINEL};
use crate::test_::unittests::objects::swiss_hash_table_helpers_unittest::{
    SwissTableGroupTest, SwissTableGroupTestEmptyGroupTest, SwissTableGroupTestEmptyGroupTestVtable,
    SwissTableGroupTestMatchEmptyTest, SwissTableGroupTestMatchEmptyTestVtable, SwissTableGroupTestMatchTest,
    SwissTableGroupTestMatchTestVtable, SwissTableGroupTestVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;

impl SwissTableGroupTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl SwissTableGroupTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl SwissTableGroupTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

pub static SWISS_TABLE_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestVtable::<GroupPortableImpl> {
        destroy: SwissTableGroupTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestVtable::<GroupSse2Impl> {
        destroy: SwissTableGroupTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestVtable::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

impl SwissTableGroupTestEmptyGroupTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(this as *mut SwissTableGroupTest<GroupPortableImpl>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE);
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<usize, 8, 3>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::destroy(this as *mut SwissTableGroupTest<GroupPortableImpl>);
    }
}

impl SwissTableGroupTestEmptyGroupTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(this as *mut SwissTableGroupTest<GroupSse2Impl>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE);
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<u32, 16, 0>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::destroy(this as *mut SwissTableGroupTest<GroupSse2Impl>);
    }
}

impl SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE);
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<u32, 16, 0>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::destroy(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
    }
}

pub static EMPTY_GROUP: rt::Const<[i8; 16]> = rt::Const::new([
    SENTINEL, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY,
]);

// Tests imported from Abseil's raw_hash_set_test.cc, modified to be
// parameterized.

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTestVtable::<GroupPortableImpl> {
        destroy: SwissTableGroupTestEmptyGroupTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestEmptyGroupTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestEmptyGroupTest::<GroupPortableImpl>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTestVtable::<GroupSse2Impl> {
        destroy: SwissTableGroupTestEmptyGroupTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestEmptyGroupTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestEmptyGroupTest::<GroupSse2Impl>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTestVtable::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTestEmptyGroupTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestEmptyGroupTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestEmptyGroupTest::<GroupSse2Polyfill>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

impl SwissTableGroupTestMatchTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(this as *mut SwissTableGroupTest<GroupPortableImpl>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_PORTABLE_IMPL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) {
        Self::test_body::<{ GroupPortableImpl::WIDTH }, usize, 8, 3>(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::destroy(this as *mut SwissTableGroupTest<GroupPortableImpl>);
    }
}

impl SwissTableGroupTestMatchTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(this as *mut SwissTableGroupTest<GroupSse2Impl>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_IMPL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) {
        Self::test_body::<{ GroupSse2Impl::WIDTH }, u32, 16, 0>(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::destroy(this as *mut SwissTableGroupTest<GroupSse2Impl>);
    }
}

impl SwissTableGroupTestMatchTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_POLYFILL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) {
        Self::test_body::<{ GroupSse2Polyfill::WIDTH }, u32, 16, 0>(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::destroy(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
    }
}

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchTestVtable::<GroupPortableImpl> {
        destroy: SwissTableGroupTestMatchTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchTest::<GroupPortableImpl>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchTestVtable::<GroupSse2Impl> {
        destroy: SwissTableGroupTestMatchTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchTest::<GroupSse2Impl>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchTestVtable::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTestMatchTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchTest::<GroupSse2Polyfill>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

impl SwissTableGroupTestMatchEmptyTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(this as *mut SwissTableGroupTest<GroupPortableImpl>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_PORTABLE_IMPL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) {
        Self::test_body::<{ GroupPortableImpl::WIDTH }, usize, 8, 3>(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::destroy(this as *mut SwissTableGroupTest<GroupPortableImpl>);
    }
}

impl SwissTableGroupTestMatchEmptyTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(this as *mut SwissTableGroupTest<GroupSse2Impl>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_IMPL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) {
        Self::test_body::<{ GroupSse2Impl::WIDTH }, u32, 16, 0>(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::destroy(this as *mut SwissTableGroupTest<GroupSse2Impl>);
    }
}

impl SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
        (*this).base.base.vptr = rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_POLYFILL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) {
        Self::test_body::<{ GroupSse2Polyfill::WIDTH }, u32, 16, 0>(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::destroy(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
    }
}

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable::<GroupPortableImpl> {
        destroy: SwissTableGroupTestMatchEmptyTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchEmptyTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchEmptyTest::<GroupPortableImpl>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Impl> {
        destroy: SwissTableGroupTestMatchEmptyTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchEmptyTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchEmptyTest::<GroupSse2Impl>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTestMatchEmptyTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchEmptyTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchEmptyTest::<GroupSse2Polyfill>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));
