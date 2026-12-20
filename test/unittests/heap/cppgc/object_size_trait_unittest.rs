// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/object-size-trait-unittest.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, New, make_garbage_collected, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{
    UniquePtrObjectSizeTraitTestGarbageCollectedMixinTest, UniquePtrObjectSizeTraitTestGarbageCollectedTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::test_::unittests::copies::include::cppgc::object_size_trait::{ObjectSizeTraitGCed, ObjectSizeTraitMixin};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_object_size_trait_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_void,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest {
    pub base: TestWithHeap,
}

impl ObjectSizeTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(OBJECT_SIZE_TRAIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestVtable {
    pub destroy: unsafe fn(*mut ObjectSizeTraitTest),
    pub delete: unsafe fn(*mut ObjectSizeTraitTest),
    pub set_up: unsafe fn(*mut ObjectSizeTraitTest),
    pub tear_down: unsafe fn(*mut ObjectSizeTraitTest),
    pub test_body: unsafe fn(*mut ObjectSizeTraitTest),
    pub setup: unsafe fn(*mut ObjectSizeTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_SIZE_TRAIT_TEST_VTABLE: rt::Const<(rt::VTable<ObjectSizeTraitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectSizeTraitTestVtable {
            destroy: ObjectSizeTraitTest::destroy,
            delete: |p0| unsafe {
                ObjectSizeTraitTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = rt::table!(MIXIN_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MixinVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinWithDouble {
    pub vptr: *const rt::Table,
}

impl UnmanagedMixinWithDouble {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(UNMANAGED_MIXIN_WITH_DOUBLE_VTABLE) } }

    #[inline]
    pub unsafe fn force_v_table(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinWithDoubleVtable {
    pub force_v_table: unsafe fn(*mut UnmanagedMixinWithDouble),
}

pub static UNMANAGED_MIXIN_WITH_DOUBLE_VTABLE: rt::Const<(rt::VTable<UnmanagedMixinWithDoubleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedMixinWithDoubleVtable { force_v_table: UnmanagedMixinWithDouble::force_v_table },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_unmanaged_mixin_with_double: UnmanagedMixinWithDouble,
    pub base_mixin: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_unmanaged_mixin_with_double: UnmanagedMixinWithDouble::new(), base_mixin: Mixin::new() };
        this.base_unmanaged_mixin_with_double.vptr = rt::table!(G_CED_WITH_MIXIN_VTABLE);
        this.base_mixin.base.vptr = rt::table!(G_CED_WITH_MIXIN_VTABLE, 1);
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub force_v_table: unsafe fn(*mut GCedWithMixin),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>, rt::VTable<MixinVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: GCedWithMixinVtable {
                force_v_table: |p0| unsafe {
                    UnmanagedMixinWithDouble::force_v_table(p0 as *mut UnmanagedMixinWithDouble)
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(GCedWithMixin, base_mixin) as isize),
            type_info: std::ptr::null(),
            slots: MixinVtable {
                trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestGarbageCollectedTest {
    pub base: ObjectSizeTraitTest,
}

impl ObjectSizeTraitTestGarbageCollectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected_allocation_handle::<
            GCed,
            AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"subtle::ObjectSizeTrait<GCed>::GetSize(*obj)".as_ptr(),
                c"sizeof(GCed)".as_ptr(),
                &ObjectSizeTraitGCed::get_size(obj),
                &size_of::<GCed>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ObjectSizeTraitTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GarbageCollected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 37)).0, get_type_id_object_size_trait_test(), SuiteApiResolver::<ObjectSizeTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(), 37), SuiteApiResolver::<ObjectSizeTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(), 37), UniquePtrObjectSizeTraitTestGarbageCollectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ObjectSizeTraitTestGarbageCollectedTest>, UniquePtrObjectSizeTraitTestGarbageCollectedTest>(TestFactoryImpl::<ObjectSizeTraitTestGarbageCollectedTest>::new_object_size_trait_test_garbage_collected_test())).0) as *mut TestFactoryBase)
    };
}

impl ObjectSizeTraitTestGarbageCollectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectSizeTraitTest::construct(this as *mut ObjectSizeTraitTest);
        *(this as *mut *const rt::Table) = rt::table!(OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectSizeTraitTest::destroy(this as *mut ObjectSizeTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestGarbageCollectedTestVtable {
    pub destroy: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedTest),
    pub delete: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedTest),
    pub set_up: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedTest),
    pub tear_down: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedTest),
    pub test_body: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedTest),
    pub setup: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectSizeTraitTestGarbageCollectedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectSizeTraitTestGarbageCollectedTestVtable {
        destroy: ObjectSizeTraitTestGarbageCollectedTest::destroy,
        delete: |p0| unsafe {
            ObjectSizeTraitTestGarbageCollectedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectSizeTraitTestGarbageCollectedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestGarbageCollectedMixinTest {
    pub base: ObjectSizeTraitTest,
}

impl ObjectSizeTraitTestGarbageCollectedMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            GCedWithMixin,
            AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mixin = &raw mut (*obj).base_mixin;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void::<GCedWithMixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(&mixin)".as_ptr(),
                c"obj".as_ptr(),
                &(mixin as *mut rt::c_void),
                &raw const obj,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"subtle::ObjectSizeTrait<Mixin>::GetSize(mixin)".as_ptr(),
                c"sizeof(GCedWithMixin)".as_ptr(),
                &ObjectSizeTraitMixin::get_size(mixin),
                &size_of::<GCedWithMixin>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_size_trait_test_garbage_collected_mixin_test_test_info() {
    *OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ObjectSizeTraitTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GarbageCollectedMixin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 42)).0, get_type_id_object_size_trait_test(), SuiteApiResolver::<ObjectSizeTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(), 42), SuiteApiResolver::<ObjectSizeTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(), 42), UniquePtrObjectSizeTraitTestGarbageCollectedMixinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ObjectSizeTraitTestGarbageCollectedMixinTest>, UniquePtrObjectSizeTraitTestGarbageCollectedMixinTest>(TestFactoryImpl::<ObjectSizeTraitTestGarbageCollectedMixinTest>::new_object_size_trait_test_garbage_collected_mixin_test())).0) as *mut TestFactoryBase)
    };
}

impl ObjectSizeTraitTestGarbageCollectedMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectSizeTraitTest::construct(this as *mut ObjectSizeTraitTest);
        *(this as *mut *const rt::Table) = rt::table!(OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectSizeTraitTest::destroy(this as *mut ObjectSizeTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestGarbageCollectedMixinTestVtable {
    pub destroy: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedMixinTest),
    pub delete: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedMixinTest),
    pub set_up: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedMixinTest),
    pub tear_down: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedMixinTest),
    pub test_body: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedMixinTest),
    pub setup: unsafe fn(*mut ObjectSizeTraitTestGarbageCollectedMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectSizeTraitTestGarbageCollectedMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectSizeTraitTestGarbageCollectedMixinTestVtable {
        destroy: ObjectSizeTraitTestGarbageCollectedMixinTest::destroy,
        delete: |p0| unsafe {
            ObjectSizeTraitTestGarbageCollectedMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectSizeTraitTestGarbageCollectedMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
