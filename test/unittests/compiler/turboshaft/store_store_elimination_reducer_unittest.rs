// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrStoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceStoreStoreEliminationReducer, AssemblerOpInterfaceVariableReducer,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::operations::{LoadOpKind, OperationT, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerStoreStoreEliminationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_store_store_elimination_reducer_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_5, assert_true, assert_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest {
    pub base: ReducerTest,
}

rt::derives!(StoreStoreEliminationReducerTest, base: ReducerTest);

impl StoreStoreEliminationReducerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STORE_STORE_ELIMINATION_REDUCER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestVtable {
    pub destroy: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub delete: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub set_up: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub tear_down: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub test_body: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub setup: unsafe fn(*mut StoreStoreEliminationReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STORE_STORE_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(
    rt::VTable<StoreStoreEliminationReducerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StoreStoreEliminationReducerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest {
    pub base: StoreStoreEliminationReducerTest,
}

rt::derives!(StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest, base: StoreStoreEliminationReducerTest);

impl StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self
                .create_from_graph::<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure>(
                    1,
                    Ptr::to(&mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure {
                        _empty: 0
                    })
                )
        );
        test.run::<AssemblerStoreStoreEliminationReducer, StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>>();
        let store0_out =
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"store0".p(), rt::zeroed!(allocator<i8>))).0));
        let store64 = store0_out.get_first::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>();
        assert_true!(
            !store64.is_null(),
            c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc",
            c"store64 != nullptr",
            46
        );
        assert_eq!(
            store64.kind.p(),
            Ptr::to(&mut LoadOpKind::tagged_base()),
            LoadOpKind,
            LoadOpKind,
            c"store64->kind",
            c"StoreOp::Kind::TaggedBase()",
            c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc",
            47
        );
        assert_eq_5!(
            store64.stored_rep.p(),
            Ptr::to(&mut MemoryRepresentation::uint64()),
            c"store64->stored_rep",
            c"MemoryRepresentation::Uint64()",
            c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc",
            48
        );
        assert_eq!(
            store64.write_barrier.p(),
            Ptr::to(&mut WriteBarrierKind::NoWriteBarrier),
            WriteBarrierKind,
            WriteBarrierKind,
            c"store64->write_barrier",
            c"WriteBarrierKind::kNoWriteBarrier",
            c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc",
            49
        );
        let store1_out =
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"store1".p(), rt::zeroed!(allocator<i8>))).0));
        assert_true_2!(
            store1_out.is_empty(),
            c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc",
            c"store1_out.IsEmpty()",
            52
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StoreStoreEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeObjectInitialzationStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 16)).0), get_type_id_store_store_elimination_reducer_test(), SuiteApiResolver::<StoreStoreEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".p(), 16), SuiteApiResolver::<StoreStoreEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".p(), 16), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest>(TestFactoryImpl::<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest>::new_store_store_elimination_reducer_test_merge_object_initialzation_store_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure {
    pub _empty: u8,
}

impl StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let param0 = asm.get_parameter::<Object>(0).base;
        let heap_const0 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .heap_constant(asm.factory().undefined_value())
            .base;
        let heap_const1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .heap_constant(asm.factory().null_value())
            .base;
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store(
            param0,
            heap_const0,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            true,
            TRUSTED_POINTER_NULL_TAG,
        );
        let store0 = asm.call().output_graph().last_operation();
        // DCHECK(__ output_graph().Get(store0).template Is<StoreOp>());
        asm.capture(store0, Ptr::to(&mut rt::scoped(string::with_value(c"store0".p(), rt::zeroed!(allocator<i8>))).0));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store(
            param0,
            heap_const1,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::any_tagged(),
            WriteBarrierKind::NoWriteBarrier,
            4,
            true,
            TRUSTED_POINTER_NULL_TAG,
        );
        let store1 = asm.call().output_graph().last_operation();
        // DCHECK(__ output_graph().Get(store1).template Is<StoreOp>());
        asm.capture(store1, Ptr::to(&mut rt::scoped(string::with_value(c"store1".p(), rt::zeroed!(allocator<i8>))).0));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(param0);
    }
}

impl StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StoreStoreEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STORE_STORE_ELIMINATION_REDUCER_TEST_MERGE_OBJECT_INITIALZATION_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StoreStoreEliminationReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestVtable {
    pub destroy: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub delete: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub set_up: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub tear_down: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub test_body: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub setup: unsafe fn(
        *mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STORE_STORE_ELIMINATION_REDUCER_TEST_MERGE_OBJECT_INITIALZATION_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
