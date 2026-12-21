// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc

use crate::src::compiler::turboshaft::index::V;
use crate::src::compiler::turboshaft::representations::WordRepresentation;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::wasm_module::WasmGlobal;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, assert_true, expect_eq, expect_false, expect_true,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrLateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest,
    UniquePtrLateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest,
    UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest,
    UniquePtrLateLoadEliminationReducerTestStoreInt32LoadInt32Test,
    UniquePtrLateLoadEliminationReducerTestStoreInt64LoadInt64Test,
    UniquePtrWasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest,
    UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest,
    UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest,
    UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest,
    UniquePtrWasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest,
    UniquePtrWasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest,
    UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest,
    UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor, AssemblerOpInterfaceVariableReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::{CaptureHelper, ReducerTest, TestInstance};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerLateLoadEliminationReducer, AssemblerWasmLoadEliminationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_late_load_elimination_reducer_test, get_type_id_wasm_late_load_elimination_reducer_test,
    get_type_id_wasm_load_elimination_reducer_test,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    assert_eq, assert_eq_3, assert_eq_5, assert_false, assert_false_2, assert_ne, assert_ne_2, assert_ne_3,
    assert_true_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::HEAP_OBJECT_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::New;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::vector_of_initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::signature::FunctionSig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::access_builder::AccessBuilder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::{AssemblerData, EmitProjectionReducer};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{
    Any, OptionalOpIndex, Untagged, VTraitsWord32, VTraitsWord64, Word32, Word64, WordWithBits,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, LoadOp, LoadOpKind, OpEffects, OperationT, ReturnOp, SelectOp, StructGetOp, TaggedBitcastOp,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::wasm_compiler_definitions::CheckForNull;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::Object;
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::constant_expression::ConstantExpression;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, TypeIndex, ValueType, WASM_I32};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::WasmModule;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::flag_utils::FlagScope;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{EqHelper, TestSetupShouldBeSpelledSetUp};
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

// Use like this:
// V<...> C(my_var) = ...

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest {
    pub base: ReducerTest,
    pub flag_load_elimination: FlagScope<bool>,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTest, base: ReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE));
        self.flag_load_elimination.destroy();
        ReducerTest::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ReducerTest>().m() = rt::zeroed!(ReducerTest);
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE));
        self.flag_load_elimination.construct(V8_FLAGS.p().turboshaft_load_elimination.p(), true);
    }

    #[inline]
    pub unsafe fn store_to_object(
        &self,
        asm: Ptr<TestInstance>,
        object: V<HeapObject>,
        offset: V<Word64>,
        value: V<Any>,
        memory_rep: MemoryRepresentation,
        write_barrier_kind: WriteBarrierKind,
        initializing_transitioning: bool,
    ) {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_optional_op_index(
            object.base,
            OptionalOpIndex::from_op_index(offset.base),
            value.base,
            LoadOpKind::tagged_base(),
            memory_rep,
            write_barrier_kind,
            HEAP_OBJECT_TAG,
            initializing_transitioning as u8,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn create_simple_store_load_test<T: Copy, const N: usize>(
        &self,
        ret: Ptr<TestInstance>,
        mut store_rep: MemoryRepresentation,
        mut load_rep: MemoryRepresentation,
    ) where
        T: HasRep,
        V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        let mut t = rt::room!([RegisterRepresentation; 2]);
        *t.p().cast::<RegisterRepresentation>().m() = RegisterRepresentation::tagged();
        *t.p().cast::<RegisterRepresentation>().add(1).m() = <T as HasRep>::value().base;
        let parameter_types = initializer_list::<RegisterRepresentation>::of(t.p().raw());
        self.create_from_graph_register_representation::<CreateSimpleStoreLoadTestClosure<WordWithBits<N>>>(
            ret,
            vector_of_initializer_list(parameter_types),
            Ptr::to(&mut CreateSimpleStoreLoadTestClosure::<WordWithBits<N>> {
                this_: self.p(),
                store_rep: store_rep.p(),
                load_rep: load_rep.p(),
                _of: PhantomData,
            }),
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateSimpleStoreLoadTestClosure<T> {
    pub this_: Ptr<LateLoadEliminationReducerTest>,
    pub store_rep: Ptr<MemoryRepresentation>,
    pub load_rep: Ptr<MemoryRepresentation>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> CreateSimpleStoreLoadTestClosure<WordWithBits<N>> {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>)
    where
        V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        let object = V::<HeapObject>::cast(asm.get_parameter::<Object>(0));
        let offset =
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_ptr_constant(5);
        let value: V<WordWithBits<N>> = {
            let a = asm.get_parameter::<WordWithBits<N>>(1).base;
            rt::scoped!(string, t = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<WordWithBits<N>>::from_op_index(t_2.assign(a))
        };
        self.this_.store_to_object(
            asm,
            object,
            offset,
            <V<Any> as New<V<WordWithBits<N>>, WordWithBits<N>>>::new(value),
            *self.store_rep,
            WriteBarrierKind::NoWriteBarrier,
            false,
        );
        let load: V<Word32> = {
            let a = self.this_.load_from_object(asm, object, offset, *self.load_rep).base;
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(load.base);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub setup: unsafe fn(*mut LateLoadEliminationReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<LateLoadEliminationReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestVtable {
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

pub trait HasRep: Sized {
    unsafe fn value() -> WordRepresentation;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestStoreInt32LoadInt32Test, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_simple_store_load_test::<VTraitsWord32, 32>(
                MemoryRepresentation::int32(),
                MemoryRepresentation::int32()
            )
        );
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        let ret_ = test
            .graph()
            .get_mut(test.graph().last_operation())
            .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            ret_.p(),
            ReturnOp,
            c"ret",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            93
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut ret_.return_values().size()),
            u32,
            usize,
            c"1U",
            c"ret->return_values().size()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            94
        );
        let ret_val = *ret_.return_values().index(0);
        assert_true!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0))
                .is(ret_val),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"value\").Is(ret_val)",
            97
        );
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"load\").IsEmpty()",
            98
        );
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Store_Int32_Load_Int32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 84)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 84), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 84), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestStoreInt32LoadInt32Test>(TestFactoryImpl::<LateLoadEliminationReducerTestStoreInt32LoadInt32Test>::new_late_load_elimination_reducer_test_store_int32_load_int32_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT32_LOAD_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt32LoadInt32TestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt32LoadInt32Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt32LoadInt32Test),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt32LoadInt32Test),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt32LoadInt32Test),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt32LoadInt32Test),
    pub setup:
        unsafe fn(*mut LateLoadEliminationReducerTestStoreInt32LoadInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT32_LOAD_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTestStoreInt32LoadInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LateLoadEliminationReducerTestStoreInt32LoadInt32TestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestStoreInt64LoadInt64Test, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_simple_store_load_test::<VTraitsWord64, 64>(
                MemoryRepresentation::int64(),
                MemoryRepresentation::int64()
            )
        );
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        let ret_ = test
            .graph()
            .get_mut(test.graph().last_operation())
            .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            ret_.p(),
            ReturnOp,
            c"ret",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            110
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut ret_.return_values().size()),
            u32,
            usize,
            c"1U",
            c"ret->return_values().size()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            111
        );
        let ret_val = *ret_.return_values().index(0);
        assert_true!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0))
                .is(ret_val),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"value\").Is(ret_val)",
            114
        );
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"load\").IsEmpty()",
            115
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_store_int64_load_int64_test_test_info() {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Store_Int64_Load_Int64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 101), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestStoreInt64LoadInt64Test>(TestFactoryImpl::<LateLoadEliminationReducerTestStoreInt64LoadInt64Test>::new_late_load_elimination_reducer_test_store_int64_load_int64_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt64LoadInt64TestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt64LoadInt64Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt64LoadInt64Test),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt64LoadInt64Test),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt64LoadInt64Test),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestStoreInt64LoadInt64Test),
    pub setup:
        unsafe fn(*mut LateLoadEliminationReducerTestStoreInt64LoadInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTestStoreInt64LoadInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LateLoadEliminationReducerTestStoreInt64LoadInt64TestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// => Load[Int32]
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self
                .create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure>(
                    2,
                    Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
                        _empty: 0
                    })
                )
        );
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // Load should have been replaced by an int32 load.
        let load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            201
        );
        assert_eq_5!(
            load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::int32()),
            c"load->loaded_rep",
            c"MemoryRepresentation::Int32()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            202
        );
        assert_eq!(
            load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::word32()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"load->result_rep",
            c"RegisterRepresentation::Word32()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            203
        );
        // The truncation chain should have been eliminated.
        assert_true!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"truncate\").IsEmpty()",
            206
        );
        // The select uses the load as condition directly.
        let result = test.get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            result.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"result",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            210
        );
        assert_eq_3!(
            Ptr::to(&mut test.graph().get_mut(result.cond().base)),
            load.p(),
            c"&test.graph().Get(result->cond())",
            c"load",
            211
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_test_test_info() {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_Foldable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 183), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest>::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_VTABLE));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // => Load[Int32]
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because Load[Tagged] has another non-truncating use.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure>(1, Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // Load should still be tagged.
        let load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            238
        );
        assert_eq_5!(
            load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::any_tagged()),
            c"load->loaded_rep",
            c"MemoryRepresentation::AnyTagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            239
        );
        assert_eq!(
            load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::tagged()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"load->result_rep",
            c"RegisterRepresentation::Tagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            240
        );
        // The truncation chain should still be present.
        assert_false_2!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"truncate\").IsEmpty()",
            243
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_use_test_test_info()
{
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_NonFoldable_AdditionalUse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 222), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_use_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_VTABLE
        ));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because Load[Tagged] has another non-truncating use.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_VTABLE: rt::Const<
    (rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because there is another non-truncated Load that is
/// elminated by LateLoadElimination that adds additional uses.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure>(1, Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // Load should still be tagged.
        let load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            276
        );
        assert_eq_5!(
            load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::any_tagged()),
            c"load->loaded_rep",
            c"MemoryRepresentation::AnyTagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            277
        );
        assert_eq!(
            load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::tagged()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"load->result_rep",
            c"RegisterRepresentation::Tagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            278
        );
        // The truncation chain should still be present.
        assert_false!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"truncate\").IsEmpty()",
            281
        );
        // The other load has been eliminated.
        if !false {
            assert_true_2!(
                test.get_capture(Ptr::to(
                    &mut rt::scoped(string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>))).0
                ))
                .is_empty(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"test.GetCapture(\"other_load\").IsEmpty()",
                285
            );
        }
        // The select's input is the first load.
        let result = test.get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            result.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"result",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            290
        );
        assert_eq_3!(
            Ptr::to(&mut test.graph().get_mut(result.vfalse().base)),
            load.p(),
            c"&test.graph().Get(result->vfalse())",
            c"load",
            291
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replacing_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 255)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 255), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 255), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replacing_other_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE
        ));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because there is another non-truncated Load that is
        // elminated by LateLoadElimination that adds additional uses.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// => Load[Int32]
/// because the other load that is eliminated by LateLoadElimination is also a
/// truncating load.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure>(1, Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // Load should have been replaced by an int32 load.
        let load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            327
        );
        assert_eq_5!(
            load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::int32()),
            c"load->loaded_rep",
            c"MemoryRepresentation::Int32()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            328
        );
        assert_eq!(
            load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::word32()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"load->result_rep",
            c"RegisterRepresentation::Word32()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            329
        );
        // Both truncation chains should have been eliminated.
        assert_true!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"truncate\").IsEmpty()",
            332
        );
        assert_true!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"other_truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"other_truncate\").IsEmpty()",
            333
        );
        // The other load should have been eliminated.
        if !false {
            assert_true_2!(
                test.get_capture(Ptr::to(
                    &mut rt::scoped(string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>))).0
                ))
                .is_empty(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"test.GetCapture(\"other_load\").IsEmpty()",
                337
            );
        }
        // The select uses the load as condition and the second input directly.
        let result = test.get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            result.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"result",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            342
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_operation_load_op(c"&test.graph().Get(result->cond())".p(), c"load".p(), Ptr::to(&mut test.graph().get_mut(result.cond().base)), load.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(),
                            343,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        assert_eq_3!(
            Ptr::to(&mut test.graph().get_mut(result.vfalse().base)),
            load.p(),
            c"&test.graph().Get(result->vfalse())",
            c"load",
            344
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_replacing_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_Foldable_ReplacingOtherLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 304)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 304), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_replacing_other_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE
        ));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // => Load[Int32]
        // because the other load that is eliminated by LateLoadElimination is also a
        // truncating load.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because this load is replaced by another load that has
/// non-truncated uses.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure>(1, Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // The other load should still be tagged.
        let other_load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            other_load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"other_load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            377
        );
        assert_eq_5!(
            other_load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::any_tagged()),
            c"other_load->loaded_rep",
            c"MemoryRepresentation::AnyTagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            378
        );
        assert_eq!(
            other_load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::tagged()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"other_load->result_rep",
            c"RegisterRepresentation::Tagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            379
        );
        // The truncation chain should still be present.
        let truncate = test.get_captured_as::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            truncate.p(),
            Ptr::to(&mut Ptr::null()),
            ChangeOp,
            c"truncate",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            383
        );
        // ... but the input is now the other load.
        let bitcast = (*test.graph().get_mut(truncate.input::<Untagged>().base)).cast_mut::<TaggedBitcastOp>();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_load_op(c"other_load".p(), c"&test.graph().Get(bitcast.input())".p(), other_load.p(), Ptr::to(&mut test.graph().get_mut(bitcast.input()))));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(),
                            387,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        // The load has been eliminated.
        if !false {
            assert_true_2!(
                test.get_capture(Ptr::to(
                    &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0
                ))
                .is_empty(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"test.GetCapture(\"load\").IsEmpty()",
                391
            );
        }
        // The select's input is unchanged.
        let result = test.get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            result.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"result",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            396
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_operation_change_op(c"&test.graph().Get(result->cond())".p(), c"truncate".p(), Ptr::to(&mut test.graph().get_mut(result.cond().base)), truncate.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(),
                            397,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        assert_eq_3!(
            Ptr::to(&mut test.graph().get_mut(result.vfalse().base)),
            other_load.p(),
            c"&test.graph().Get(result->vfalse())",
            c"other_load",
            398
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replaced_by_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 356)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 356), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replaced_by_other_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE
        ));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because this load is replaced by another load that has
        // non-truncated uses.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// => Load[Int32]
/// because the other load that is replacing the load is also a truncating load.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure>(1, Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // The other load should be replaced by an int32 load.
        let other_load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            other_load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"other_load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            434
        );
        assert_eq_5!(
            other_load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::int32()),
            c"other_load->loaded_rep",
            c"MemoryRepresentation::Int32()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            435
        );
        assert_eq!(
            other_load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::word32()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"other_load->result_rep",
            c"RegisterRepresentation::Word32()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            436
        );
        // The truncation chains should be eliminated.
        assert_true!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"truncate\").IsEmpty()",
            439
        );
        assert_true!(
            test.get_capture(Ptr::to(
                &mut rt::scoped(string::with_value(c"other_truncate".p(), rt::zeroed!(allocator<i8>))).0
            ))
            .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"other_truncate\").IsEmpty()",
            440
        );
        // The load has been eliminated.
        if !false {
            assert_true_2!(
                test.get_capture(Ptr::to(
                    &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0
                ))
                .is_empty(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"test.GetCapture(\"load\").IsEmpty()",
                444
            );
        }
        // The select uses the other load as condition and the second input directly.
        let result = test.get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            result.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"result",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            449
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_operation_load_op(c"&test.graph().Get(result->cond())".p(), c"other_load".p(), Ptr::to(&mut test.graph().get_mut(result.cond().base)), other_load.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(),
                            450,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        assert_eq_3!(
            Ptr::to(&mut test.graph().get_mut(result.vfalse().base)),
            other_load.p(),
            c"&test.graph().Get(result->vfalse())",
            c"other_load",
            451
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_replaced_by_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_Foldable_ReplacedByOtherLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 410)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 410), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_replaced_by_other_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE
        ));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // => Load[Int32]
        // because the other load that is replacing the load is also a truncating load.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestVtable {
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

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because the bitcast_tagged_to_word_ptr_for_tag_and_smi_bits has an
/// additional (potentially non-truncating) use.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure>(1, Ptr::to(&mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // The load should still be tagged.
        let other_load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            other_load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"other_load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            481
        );
        assert_eq_5!(
            other_load.loaded_rep.p(),
            Ptr::to(&mut MemoryRepresentation::any_tagged()),
            c"other_load->loaded_rep",
            c"MemoryRepresentation::AnyTagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            482
        );
        assert_eq!(
            other_load.result_rep.p(),
            Ptr::to(&mut RegisterRepresentation::tagged()),
            RegisterRepresentation,
            RegisterRepresentation,
            c"other_load->result_rep",
            c"RegisterRepresentation::Tagged()",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            483
        );
        // The truncation chain should still be present.
        let truncate = test.get_captured_as::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            truncate.p(),
            Ptr::to(&mut Ptr::null()),
            ChangeOp,
            c"truncate",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            487
        );
        // The select's input is unchanged.
        let result = test.get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            result.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"result",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            491
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_operation_change_op(c"&test.graph().Get(result->cond())".p(), c"truncate".p(), Ptr::to(&mut test.graph().get_mut(result.cond().base)), truncate.p()));
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(),
                        492,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_bitcast_use_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 463)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 463), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 463), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_bitcast_use_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_VTABLE
        ));
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because the bitcast_tagged_to_word_ptr_for_tag_and_smi_bits has an
        // additional (potentially non-truncating) use.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure>(vector_of_initializer_list(initializer_list::of(&[RegisterRepresentation::tagged(), RegisterRepresentation::tagged(), RegisterRepresentation::word_ptr()])), Ptr::to(&mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // load1 MUST NOT be eliminated because obj1 may alias obj2 at runtime!
        let load1 = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_3!(
            load1.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            531
        );
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_indexed_store_invalidates_offset_on_other_object_test_test_info()
{
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedStore_Invalidates_Offset_On_Other_Object".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 498)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 498), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 498), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest>(TestFactoryImpl::<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest>::new_late_load_elimination_reducer_test_indexed_store_invalidates_offset_on_other_object_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_VTABLE: rt::Const<
    (rt::VTable<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(TestInstance, effects_test = self.create_from_graph::<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure>(2, Ptr::to(&mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure { _empty: 0 })));
            let map_op = effects_test
                .get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"map_op".p(), rt::zeroed!(allocator<i8>))).0))
                .get();
            expect_true!(
                map_op.effects().can_write(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"map_op->Effects().can_write()",
                548
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = map_op.effects();
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.can_allocate_bit()),
                            expected_result: true,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                    );
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"map_op->Effects().can_allocate".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            549,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            let set_op = effects_test
                .get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"set_op".p(), rt::zeroed!(allocator<i8>))).0))
                .get();
            expect_true!(
                set_op.effects().can_write(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"set_op->Effects().can_write()",
                552
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = set_op.effects();
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.can_allocate_bit()),
                            expected_result: true,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                    );
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"set_op->Effects().can_allocate".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            553,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            let int32_op = effects_test
                .get_capture(Ptr::to(
                    &mut rt::scoped(string::with_value(c"int32_op".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .get();
            expect_false!(
                int32_op.effects().can_write(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"int32_op->Effects().can_write()",
                556
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = int32_op.effects();
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.can_allocate_bit()),
                            expected_result: false,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                    );
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"int32_op->Effects().can_allocate".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            557,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(OpEffects);
                    t = int32_op.effects();
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t.produces.load_heap_memory()),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(
                    c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                );
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"int32_op->Effects().produces.load_heap_memory".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        558,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut AccessBuilder::for_cons_string_first().offset),
            Ptr::to(&mut AccessBuilder::for_thin_string_actual().offset),
            i32,
            i32,
            c"AccessBuilder::ForConsStringFirst().offset",
            c"AccessBuilder::ForThinStringActual().offset",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            562
        );
        rt::object!(TestInstance, test = self.create_from_graph::<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2>(3, Ptr::to(&mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 { _empty: 0 })));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // The load from the escaped ConsString must NOT be replaced with `first0`.
        let escaped_load = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"escaped_load".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            escaped_load.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"escaped_load",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            601
        );
        // Non-escaping allocations remain eligible for load elimination.
        if !false {
            assert_true_2!(
                test.get_capture(Ptr::to(
                    &mut rt::scoped(string::with_value(c"local_load".p(), rt::zeroed!(allocator<i8>))).0
                ))
                .is_empty(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"test.GetCapture(\"local_load\").IsEmpty()",
                605
            );
        }
    }
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_find_ordered_hash_entry_invalidates_string_first_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindOrderedHashEntry_Invalidates_String_First_Load".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 535)).0), get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 535), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 535), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest>::new_late_load_elimination_reducer_test_find_ordered_hash_entry_invalidates_string_first_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestVtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest),
    pub set_up: unsafe fn(*mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest),
    pub tear_down: unsafe fn(*mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest),
    pub test_body: unsafe fn(*mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest),
    pub setup: unsafe fn(
        *mut LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest {
    pub base: LateLoadEliminationReducerTest,
    pub flag_wasm_shared: FlagScope<bool>,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLateLoadEliminationReducerTest, base: LateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE));
        self.flag_wasm_shared.destroy();
        LateLoadEliminationReducerTest::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE));
        self.flag_wasm_shared.construct(V8_FLAGS.p().wasm_shared.p(), true);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestVtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub set_up: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub tear_down: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub test_body: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub setup: unsafe fn(*mut WasmLateLoadEliminationReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLateLoadEliminationReducerTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest, base: WasmLateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure>(1, Ptr::to(&mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure { _empty: 0 }), /* is_wasm */ true));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // Baseline: load elimination occurs.
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"load1\").IsEmpty()",
            644
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_trivially_eliminated_load_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmTriviallyEliminatedLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 622)).0), get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 622), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 622), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest>::new_wasm_late_load_elimination_reducer_test_wasm_trivially_eliminated_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestVtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest),
    pub set_up: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest),
    pub tear_down: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest),
    pub test_body: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest),
    pub setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest, base: WasmLateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure>(1, Ptr::to(&mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure { _empty: 0 }), /* is_wasm */ true));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        let load1 = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No load elimination for atomics.
        // TODO(manoskouk): Improve this.
        assert_ne_3!(
            load1.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            669
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_atomics_no_elimination_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmAtomicsNoElimination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 647)).0), get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 647), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 647), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest>::new_wasm_late_load_elimination_reducer_test_wasm_atomics_no_elimination_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestVtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest),
    pub set_up: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest),
    pub tear_down: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest),
    pub test_body: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest),
    pub setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest, base: WasmLateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure>(1, Ptr::to(&mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure { _empty: 0 }), /* is_wasm */ true));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        // Baseline: load elimination happens if there exists an intervening store.
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"load1\").IsEmpty()",
            701
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_non_atomic_store_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmInterveningNonAtomicStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 672)).0), get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 672), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 672), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_non_atomic_store_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestVtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest),
    pub set_up: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest),
    pub tear_down: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest),
    pub test_body: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest),
    pub setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest, base: WasmLateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure>(1, Ptr::to(&mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure { _empty: 0 }), /* is_wasm */ true));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        let load1 = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No load elimination if there exists an intervening atomic store.
        assert_ne_3!(
            load1.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            736
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_store_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmInterveningAtomicStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 704)).0), get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 704), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 704), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_store_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestVtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest),
    pub set_up: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest),
    pub tear_down: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest),
    pub test_body: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest),
    pub setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest, base: WasmLateLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure>(1, Ptr::to(&mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure { _empty: 0 }), /* is_wasm */ true));
        test.run::<AssemblerLateLoadEliminationReducer, LateLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
        >>();
        let load1 = test.get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No load elimination if there exists an intervening atomic load.
        assert_ne_3!(
            load1.p(),
            Ptr::to(&mut Ptr::null()),
            LoadOp,
            c"load1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            771
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_load_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmInterveningAtomicLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 739)).0), get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 739), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 739), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLateLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLateLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestVtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest),
    pub set_up: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest),
    pub tear_down: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest),
    pub test_body: unsafe fn(*mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest),
    pub setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest {
    pub base: ReducerTest,
    pub flag_load_elimination: FlagScope<bool>,
    pub flag_wasm_shared: FlagScope<bool>,
    pub module: unique_ptr<WasmModule, default_delete<WasmModule>>,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTest, base: ReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE));
        self.module.destroy::<(), (), (), ()>();
        self.flag_wasm_shared.destroy();
        self.flag_load_elimination.destroy();
        ReducerTest::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ReducerTest>().m() = rt::zeroed!(ReducerTest);
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE));
        self.flag_load_elimination.construct(V8_FLAGS.p().turboshaft_wasm_load_elimination.p(), true);
        self.flag_wasm_shared.construct(V8_FLAGS.p().wasm_shared.p(), true);
        self.m().module = unique_ptr::<WasmModule, default_delete<WasmModule>>::new();
    }

    #[inline]
    pub unsafe fn setup_module(&self, shared: SharedFlag) -> Ptr<StructType> {
        self.module.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<WasmModule>()).cast::<WasmModule>();
            p.construct();
            p
        });
        let type_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            self.zone(),
            /* field_count */ 2,
            /* is_descriptor */ false,
            shared,
        );
        type_builder.add_field(WASM_I32.to_value_type(), true, 0);
        type_builder.add_field(WASM_I32.to_value_type(), true, 0);
        let type_ = type_builder.build(ComputeOffsets::ComputeOffsets);
        self.module.add_struct_type_for_testing(type_, NO_SUPER_TYPE, true, shared);
        type_
    }

    #[inline]
    pub unsafe fn make_struct_get(
        asm: Ptr<TestInstance>,
        struct_type: Ptr<StructType>,
        memory_order: optional_2<u8>,
    ) -> V<Any> {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_get(
            V::cast(asm.get_parameter::<Object>(0)),
            struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            true,
            CheckForNull::WithNullCheck,
            memory_order,
        )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub setup: unsafe fn(*mut WasmLoadEliminationReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmLoadEliminationReducerTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(true));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(true), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // Baseline: Load elimination happens.
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"get1\").IsEmpty()",
            828
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_trivially_eliminated_struct_get_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmTriviallyEliminatedStructGet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 809)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 809), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 809), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest>::new_wasm_load_elimination_reducer_test_wasm_trivially_eliminated_struct_get_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(true));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(true), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        let get1 = test.get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No load elimination for atomics.
        // TODO(manoskouk): Improve this.
        assert_ne_3!(
            get1.p(),
            Ptr::to(&mut Ptr::null()),
            StructGetOp,
            c"get1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            854
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_atomic_struct_get_no_elimination_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmAtomicStructGetNoElimination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 831)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 831), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 831), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest>::new_wasm_load_elimination_reducer_test_wasm_atomic_struct_get_no_elimination_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(true));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(true), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        let get1 = test.get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No load elimination for an intervening atomic struct_set.
        assert_ne_3!(
            get1.p(),
            Ptr::to(&mut Ptr::null()),
            StructGetOp,
            c"get1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            887
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_struct_set_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetInterveningAtomicStructSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 858)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 858), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 858), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_struct_set_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(false));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // Load elimination for non-shared struct happens.
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"get1\").IsEmpty()",
            919
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_non_shared_struct_intervening_atomic_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetOnNonSharedStructInterveningAtomicStructSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 891)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 891), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 891), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_non_shared_struct_intervening_atomic_struct_set_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestVtable {
    pub destroy:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest),
    pub delete:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest),
    pub set_up:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest),
    pub tear_down:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest),
    pub test_body:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(false));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // Load elimination happens because `fresh` is non-aliasing.
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"get1\").IsEmpty()",
            951
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_struct_set_on_fresh_struct_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetInterveningStructSetOnFreshStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 923)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 923), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 923), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_struct_set_on_fresh_struct_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_VTABLE:
    rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    pub unsafe fn test_body(&self) {
        self.module.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<WasmModule>()).cast::<WasmModule>();
            p.construct();
            p
        });
        let super_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            self.zone(),
            /* field_count */ 1,
            /* is_descriptor */ false,
            SharedFlag::new(false),
        );
        super_builder.add_field(WASM_I32.to_value_type(), true, 0);
        let super_type = super_builder.build(ComputeOffsets::ComputeOffsets);
        self.module.add_struct_type_for_testing(super_type, NO_SUPER_TYPE, false, SharedFlag::new(false));
        let sub_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            self.zone(),
            /* field_count */ 1,
            /* is_descriptor */ false,
            SharedFlag::new(false),
        );
        sub_builder.add_field(WASM_I32.to_value_type(), true, 0);
        let sub_type = sub_builder.build(ComputeOffsets::ComputeOffsets);
        self.module.add_struct_type_for_testing(
            sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            true,
            SharedFlag::new(false),
        );
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure { super_type, sub_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 1 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // The supertype struct_set must invalidate the subtype entry on `fresh`.
        let get = test.get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"get".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_3!(
            get.p(),
            Ptr::to(&mut Ptr::null()),
            StructGetOp,
            c"get",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            1004
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_after_supertype_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetOnFreshStructAfterSupertypeStructSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 955), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_after_supertype_struct_set_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
    pub super_type: Ptr<StructType>,
    pub sub_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_VTABLE:
    rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(false));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // The atomic struct_set must invalidate the entry on `fresh`.
        let get = test.get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"get".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_3!(
            get.p(),
            Ptr::to(&mut Ptr::null()),
            StructGetOp,
            c"get",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            1041
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_non_shared_struct_after_atomic_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1008)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1008), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1008), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_non_shared_struct_after_atomic_struct_set_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestVtable {
    pub destroy:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest),
    pub delete:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest),
    pub set_up:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest),
    pub tear_down:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest),
    pub test_body:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(false));
        let mut global: WasmGlobal = {
            let mut v = rt::room!(WasmGlobal);
            v.type_ = ValueType::ref_null_module_type_index(
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                SharedFlag::new(false),
                RefTypeKind::Struct,
            );
            v.mutability = true;
            v.init = ConstantExpression::new();
            *v.index_in_buffer().m() = 0;
            v.shared = SharedFlag::new(false);
            v.imported = false;
            v.exported = false;
            v.initializer_ends_with_struct_new = false;
            v
        };
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure { struct_type, global: global.p() }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // `fresh` escaped via `assert_not_null`, `WasmTypeAnnotation`, and
        // `wasm_type_cast` into `global_set`, so the `struct_set` must invalidate its
        // field.
        let get = test.get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"get".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_3!(
            get.p(),
            Ptr::to(&mut Ptr::null()),
            StructGetOp,
            c"get",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            1100
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_escaped_via_assert_not_null_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetOnFreshStructEscapedViaAssertNotNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1045)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1045), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1045), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_escaped_via_assert_not_null_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
    pub global: Ptr<WasmGlobal>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(false));
        rt::object!(TestInstance, test = self.create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure>(1, Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure { struct_type }), self.module.get(), FunctionSig::build(self.zone(), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        // Load elimination happens because `fresh` remains non-aliasing.
        assert_true_2!(
            test.get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"get".p(), rt::zeroed!(allocator<i8>))).0))
                .is_empty(),
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            c"test.GetCapture(\"get\").IsEmpty()",
            1155
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_with_type_cast_and_annotation_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetOnFreshStructWithTypeCastAndAnnotation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1104)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1104), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_with_type_cast_and_annotation_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest),
    pub tear_down:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest),
    pub test_body:
        unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest, base: WasmLoadEliminationReducerTest);

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    pub unsafe fn test_body(&self) {
        let struct_type = self.setup_module(SharedFlag::new(true));
        rt::object!(
            TestInstance,
            test = self.create_from_graph_register_representation_test_body_closure(
                vector_of_initializer_list(initializer_list::of(&[
                    RegisterRepresentation::tagged(),
                    RegisterRepresentation::word_ptr()
                ])),
                Ptr::to(&mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
                    struct_type
                }),
                self.module.get(),
                FunctionSig::build(
                    self.zone(),
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(true),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        test.run::<AssemblerWasmLoadEliminationReducer, WasmLoadEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
        >>();
        let get1 = test.get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No load elimination for an intervening atomic Store.
        assert_ne_3!(
            get1.p(),
            Ptr::to(&mut Ptr::null()),
            StructGetOp,
            c"get1",
            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
            1185
        );
    }
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_store_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructGetInterveningAtomicStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1158)).0), get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1158), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), 1158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_store_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    pub struct_type: Ptr<StructType>,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoadEliminationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoadEliminationReducerTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestVtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest),
    pub set_up: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest),
    pub tear_down: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest),
    pub test_body: unsafe fn(*mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest),
    pub setup: unsafe fn(
        *mut WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestVtable {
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
