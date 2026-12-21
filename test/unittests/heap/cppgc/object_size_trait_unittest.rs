// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/object-size-trait-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{
    UniquePtrObjectSizeTraitTestGarbageCollectedMixinTest, UniquePtrObjectSizeTraitTestGarbageCollectedTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::test_::unittests::copies::include::cppgc::object_size_trait::{ObjectSizeTraitGCed, ObjectSizeTraitMixin};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_object_size_trait_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_ge_5, expect_ne_6,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest {
    pub base: TestWithHeap,
}

rt::derives!(ObjectSizeTraitTest, base: TestWithHeap);

impl ObjectSizeTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_SIZE_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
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
        type_info: ptr::null(),
        slots: ObjectSizeTraitTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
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

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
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
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinWithDouble {
    pub vptr: Ptr<rt::Table>,
}

impl UnmanagedMixinWithDouble {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(UNMANAGED_MIXIN_WITH_DOUBLE_VTABLE)) } }

    #[inline]
    pub unsafe fn force_v_table(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinWithDoubleVtable {
    pub force_v_table: unsafe fn(*mut UnmanagedMixinWithDouble),
}

pub static UNMANAGED_MIXIN_WITH_DOUBLE_VTABLE: rt::Const<(rt::VTable<UnmanagedMixinWithDoubleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnmanagedMixinWithDoubleVtable { force_v_table: |p0| unsafe { (*p0).force_v_table() } },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_unmanaged_mixin_with_double: UnmanagedMixinWithDouble,
    pub base_mixin: Mixin,
}

rt::derives!(GCedWithMixin, base_unmanaged_mixin_with_double: UnmanagedMixinWithDouble);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_unmanaged_mixin_with_double: UnmanagedMixinWithDouble::new(), base_mixin: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
        this.base_mixin.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE, 1));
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
            type_info: ptr::null(),
            slots: GCedWithMixinVtable {
                force_v_table: |p0| unsafe { Ptr::new(p0 as *mut UnmanagedMixinWithDouble).force_v_table() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(GCedWithMixin, base_mixin) as isize),
            type_info: ptr::null(),
            slots: MixinVtable {
                trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestGarbageCollectedTest {
    pub base: ObjectSizeTraitTest,
}

rt::derives!(ObjectSizeTraitTestGarbageCollectedTest, base: ObjectSizeTraitTest);

impl ObjectSizeTraitTestGarbageCollectedTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_ge_5!(
            Ptr::to(&mut ObjectSizeTraitGCed::get_size(obj)),
            Ptr::to(&mut size_of::<GCed>()),
            c"subtle::ObjectSizeTrait<GCed>::GetSize(*obj)",
            c"sizeof(GCed)",
            c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc",
            39
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectSizeTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollected".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_type_id_object_size_trait_test(), SuiteApiResolver::<ObjectSizeTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".p(), 37), SuiteApiResolver::<ObjectSizeTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectSizeTraitTestGarbageCollectedTest>(TestFactoryImpl::<ObjectSizeTraitTestGarbageCollectedTest>::new_object_size_trait_test_garbage_collected_test())).0).release().cast())
    };
}

impl ObjectSizeTraitTestGarbageCollectedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectSizeTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectSizeTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ObjectSizeTraitTestGarbageCollectedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTestGarbageCollectedMixinTest {
    pub base: ObjectSizeTraitTest,
}

rt::derives!(ObjectSizeTraitTestGarbageCollectedMixinTest, base: ObjectSizeTraitTest);

impl ObjectSizeTraitTestGarbageCollectedMixinTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        let mixin = rt::base_after!(obj, UnmanagedMixinWithDouble, Mixin);
        expect_ne_6!(
            Ptr::to(&mut mixin.cast()),
            obj.p(),
            GCedWithMixin,
            c"static_cast<void*>(&mixin)",
            c"obj",
            c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc",
            45
        );
        expect_ge_5!(
            Ptr::to(&mut ObjectSizeTraitMixin::get_size(mixin)),
            Ptr::to(&mut size_of::<GCedWithMixin>()),
            c"subtle::ObjectSizeTrait<Mixin>::GetSize(mixin)",
            c"sizeof(GCedWithMixin)",
            c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc",
            47
        );
    }
}

pub static OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_size_trait_test_garbage_collected_mixin_test_test_info() {
    *OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectSizeTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 42)).0), get_type_id_object_size_trait_test(), SuiteApiResolver::<ObjectSizeTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".p(), 42), SuiteApiResolver::<ObjectSizeTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".p(), 42), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectSizeTraitTestGarbageCollectedMixinTest>(TestFactoryImpl::<ObjectSizeTraitTestGarbageCollectedMixinTest>::new_object_size_trait_test_garbage_collected_mixin_test())).0).release().cast())
    };
}

impl ObjectSizeTraitTestGarbageCollectedMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectSizeTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_SIZE_TRAIT_TEST_GARBAGE_COLLECTED_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectSizeTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ObjectSizeTraitTestGarbageCollectedMixinTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
