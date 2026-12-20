// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_local_handle::New;
use crate::lib::initializer_list::{InitializerListWord32, initializer_list};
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
    UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest, UniquePtrWasmModule, allocator,
    make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitterVariableReducer, ReducerBase};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{FindOrderedHashEntry, FindOrderedHashEntryArguments};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, ConstOrVWord64, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnion, UntaggedUnionFloat32,
    UntaggedUnionWord32, V, VTraitsWord32, VTraitsWord64, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, LoadOp, LoadOpKind, OpEffects, Operation, OperationT, ReturnOp, SelectOp, StructGetOp, StructSetOpKind,
    TaggedBitcastOp,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, memory_representation_enum,
};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::union::UnionWasmCustomMap;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::struct_types::{ComputeOffsets, StructType, StructTypeBaseBuilderImplStructTypeZone};
use crate::src::wasm::value_type::{ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, TypeIndex, ValueType, WASM_I32};
use crate::src::wasm::wasm_module::{WasmGlobal, WasmModule};
use crate::src::wasm::wasm_objects::{WasmStruct, WasmTrustedInstanceData};
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest;
use crate::test_::unittests::compiler::turboshaft::duplication_optimization_reducer_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{
    CaptureHelper, CapturedOperation, ReducerTest, TestInstance,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_late_load_elimination_reducer_test, get_type_id_wasm_late_load_elimination_reducer_test,
    get_type_id_wasm_load_elimination_reducer_test,
};
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne, cmp_helper_ne_ptr_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

// Use like this:
// V<...> C(my_var) = ...

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest {
    pub base: ReducerTest,
    pub flag_load_elimination: FlagScope<bool>,
}

impl LateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::destroy(&raw mut (*this).flag_load_elimination);
        ReducerTest::destroy(this as *mut ReducerTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ReducerTest) = rt::zeroed!(ReducerTest);
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::construct(
            &raw mut (*this).flag_load_elimination,
            &raw mut (*V8_FLAGS.p()).turboshaft_load_elimination,
            true,
        );
    }

    #[inline]
    pub unsafe fn store_to_object(
        this: *mut Self,
        asm: *mut TestInstance,
        object: V<HeapObject>,
        offset: V<WordWithBits<64>>,
        value: V<Any>,
        memory_rep: MemoryRepresentation,
        write_barrier_kind: WriteBarrierKind,
        initializing_transitioning: bool,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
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
    pub unsafe fn load_from_object(
        this: *mut Self,
        asm: *mut TestInstance,
        object: V<HeapObject>,
        offset: V<WordWithBits<64>>,
        memory_rep: MemoryRepresentation,
    ) -> V<WordWithBits<32>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            object.base,
            OptionalOpIndex::from_op_index(offset.base),
            LoadOpKind::tagged_base(),
            memory_rep,
            HEAP_OBJECT_TAG,
            0,
        ))
    }

    #[inline]
    pub unsafe fn create_simple_store_load_test_word32(
        ret: *mut TestInstance,
        this: *mut Self,
        mut store_rep: MemoryRepresentation,
        mut load_rep: MemoryRepresentation,
    ) {
        let mut t = rt::room!([RegisterRepresentation; 2]);
        *(&raw mut t as *mut RegisterRepresentation) = RegisterRepresentation::tagged();
        *(&raw mut t as *mut RegisterRepresentation).add(1) = VTraitsWord32::REP.base;
        let parameter_types = initializer_list::<RegisterRepresentation> {
            __begin: &raw mut t as *const RegisterRepresentation,
            __size: 2,
        };
        ReducerTest::create_from_graph_register_representation::<CreateSimpleStoreLoadTestClosure<WordWithBits<32>>>(
            ret,
            this as *mut ReducerTest,
            vector_of_initializer_list::<RegisterRepresentation>(parameter_types),
            &CreateSimpleStoreLoadTestClosure::<WordWithBits<32>> {
                this_: this,
                store_rep: &raw mut store_rep,
                load_rep: &raw mut load_rep,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn create_simple_store_load_test_word64(
        ret: *mut TestInstance,
        this: *mut Self,
        mut store_rep: MemoryRepresentation,
        mut load_rep: MemoryRepresentation,
    ) {
        let mut t = rt::room!([RegisterRepresentation; 2]);
        *(&raw mut t as *mut RegisterRepresentation) = RegisterRepresentation::tagged();
        *(&raw mut t as *mut RegisterRepresentation).add(1) = VTraitsWord64::REP.base;
        let parameter_types = initializer_list::<RegisterRepresentation> {
            __begin: &raw mut t as *const RegisterRepresentation,
            __size: 2,
        };
        ReducerTest::create_from_graph_register_representation::<CreateSimpleStoreLoadTestClosure<WordWithBits<64>>>(
            ret,
            this as *mut ReducerTest,
            vector_of_initializer_list::<RegisterRepresentation>(parameter_types),
            &CreateSimpleStoreLoadTestClosure::<WordWithBits<64>> {
                this_: this,
                store_rep: &raw mut store_rep,
                load_rep: &raw mut load_rep,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateSimpleStoreLoadTestClosure<T> {
    pub this_: *mut LateLoadEliminationReducerTest,
    pub store_rep: *mut MemoryRepresentation,
    pub load_rep: *mut MemoryRepresentation,
    pub _of: std::marker::PhantomData<T>,
}

impl<const N: usize> CreateSimpleStoreLoadTestClosure<WordWithBits<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance)
    where
        V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        let object = V::<HeapObject>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0));
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_ptr_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            5,
        );
        let value: V<WordWithBits<N>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = TestInstance::get_parameter::<WordWithBits<N>>(asm, 1).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<N>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        LateLoadEliminationReducerTest::store_to_object(
            (*this).this_,
            asm,
            object,
            offset,
            <V<Any> as New<V<WordWithBits<N>>, WordWithBits<N>>>::new(value),
            *(*this).store_rep,
            WriteBarrierKind::NoWriteBarrier,
            false,
        );
        let load: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                LateLoadEliminationReducerTest::load_from_object((*this).this_, asm, object, offset, *(*this).load_rep)
                    .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            load.base,
        );
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<LateLoadEliminationReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestVtable {
            destroy: LateLoadEliminationReducerTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl<const N: usize> Call for CreateSimpleStoreLoadTestClosure<WordWithBits<N>>
where
    V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        CreateSimpleStoreLoadTestClosure::<WordWithBits<N>>::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = LateLoadEliminationReducerTest::create_simple_store_load_test_word32(
                this as *mut LateLoadEliminationReducerTest,
                MemoryRepresentation::int32(),
                MemoryRepresentation::int32()
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
            TestInstance::graph(test),
            Graph::last_operation(TestInstance::graph(test)),
        )) as *const ReturnOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<ReturnOp>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const ret_,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"ret->return_values().size()".as_ptr(),
                &1,
                &ReturnOp::return_values(ret_).size(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let ret_val = *ReturnOp::return_values(ret_).index(0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is(
                            TestInstance::get_capture(test, t.live()),
                            ret_val,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"value\").Is(ret_val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestStoreInt32LoadInt32Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Store_Int32_Load_Int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrLateLoadEliminationReducerTestStoreInt32LoadInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LateLoadEliminationReducerTestStoreInt32LoadInt32Test>>(TestFactoryImplVtable::<LateLoadEliminationReducerTestStoreInt32LoadInt32Test>::new_late_load_elimination_reducer_test_store_int32_load_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT32_LOAD_INT32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT32_LOAD_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTestStoreInt32LoadInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTestStoreInt32LoadInt32TestVtable {
        destroy: LateLoadEliminationReducerTestStoreInt32LoadInt32Test::destroy,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTestStoreInt32LoadInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: LateLoadEliminationReducerTestStoreInt32LoadInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = LateLoadEliminationReducerTest::create_simple_store_load_test_word64(
                this as *mut LateLoadEliminationReducerTest,
                MemoryRepresentation::int64(),
                MemoryRepresentation::int64()
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
            TestInstance::graph(test),
            Graph::last_operation(TestInstance::graph(test)),
        )) as *const ReturnOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<ReturnOp>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const ret_,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"ret->return_values().size()".as_ptr(),
                &1,
                &ReturnOp::return_values(ret_).size(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let ret_val = *ReturnOp::return_values(ret_).index(0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is(
                            TestInstance::get_capture(test, t.live()),
                            ret_val,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"value\").Is(ret_val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_store_int64_load_int64_test_test_info() {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestStoreInt64LoadInt64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Store_Int64_Load_Int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrLateLoadEliminationReducerTestStoreInt64LoadInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LateLoadEliminationReducerTestStoreInt64LoadInt64Test>>(TestFactoryImplVtable::<LateLoadEliminationReducerTestStoreInt64LoadInt64Test>::new_late_load_elimination_reducer_test_store_int64_load_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTestStoreInt64LoadInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTestStoreInt64LoadInt64TestVtable {
        destroy: LateLoadEliminationReducerTestStoreInt64LoadInt64Test::destroy,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTestStoreInt64LoadInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: LateLoadEliminationReducerTestStoreInt64LoadInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// => Load[Int32]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                2,
                &LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // Load should have been replaced by an int32 load.
        let load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::Int32()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::int32(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Word32()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::word32(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The truncation chain should have been eliminated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // The select uses the load as condition directly.
        let result: *const SelectOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_test_test_info() {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_Foldable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest>,
                >(TestFactoryImplVtable::<
                    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest,
                >::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional::<Object>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                TestInstance::get_parameter::<Object>(asm, 1),
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            result.base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // => Load[Int32]
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestVtable {
        destroy: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest::destroy,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure::call(this, asm)
    }
}

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because Load[Tagged] has another non-truncating use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // Load should still be tagged.
        let load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::any_tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The truncation chain should still be present.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: false,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_use_test_test_info()
{
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_NonFoldable_AdditionalUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest,
                        >::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_use_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional::<Object>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                load,
                BranchHint::None,
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because Load[Tagged] has another non-truncating use.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_VTABLE: rt::Const<
    (rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestVtable {
        destroy: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest::destroy,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure::call(this, asm)
    }
}

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because there is another non-truncated Load that is
/// elminated by LateLoadElimination that adds additional uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // Load should still be tagged.
        let load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        276,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::any_tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The truncation chain should still be present.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: false,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        281,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // The other load has been eliminated.
        if !false {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                                TestInstance::get_capture(test, t.live()),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 285, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test.GetCapture(\"other_load\").IsEmpty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        // The select's input is the first load.
        let result: *const SelectOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replacing_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                255,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest>>(TestFactoryImplVtable::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replacing_other_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional::<Object>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                other_load,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            result.base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because there is another non-truncated Load that is
        // elminated by LateLoadElimination that adds additional uses.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestVtable {
            destroy: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure::call(
            this, asm,
        )
    }
}

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// => Load[Int32]
/// because the other load that is eliminated by LateLoadElimination is also a
/// truncating load.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // Load should have been replaced by an int32 load.
        let load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::Int32()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::int32(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Word32()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::word32(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Both truncation chains should have been eliminated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        332,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        333,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"other_truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // The other load should have been eliminated.
        if !false {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                                TestInstance::get_capture(test, t.live()),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 337, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test.GetCapture(\"other_load\").IsEmpty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        // The select uses the load as condition and the second input directly.
        let result: *const SelectOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_replacing_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_Foldable_ReplacingOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                304,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest,
                    >::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_replacing_other_load_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, other_load);
        let other_truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(other_temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    42,
                ),
                other_truncate,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tag_smi_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(result),
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // => Load[Int32]
        // because the other load that is eliminated by LateLoadElimination is also a
        // truncating load.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestVtable {
            destroy: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure::call(this, asm)
    }
}

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because this load is replaced by another load that has
/// non-truncated uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // The other load should still be tagged.
        let other_load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"other_load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*other_load).loaded_rep,
                &MemoryRepresentation::any_tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"other_load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*other_load).result_rep,
                &RegisterRepresentation::tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The truncation chain should still be present.
        let truncate: *const ChangeOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<ChangeOp>(
                &raw mut gtest_ar,
                c"truncate".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const truncate,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // ... but the input is now the other load.
        let bitcast = Operation::cast::<TaggedBitcastOp>(Graph::get_mut(
            TestInstance::graph(test),
            ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(truncate).base,
        )) as *const TaggedBitcastOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_load_op(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"&test.graph().Get(bitcast.input())".as_ptr(),
                &raw const other_load,
                &Graph::get_mut(TestInstance::graph(test), TaggedBitcastOp::input(bitcast)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The load has been eliminated.
        if !false {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                                TestInstance::get_capture(test, t.live()),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 391, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test.GetCapture(\"load\").IsEmpty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        // The select's input is unchanged.
        let result: *const SelectOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_change_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"truncate".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const truncate,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"other_load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const other_load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replaced_by_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest>>(TestFactoryImplVtable::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replaced_by_other_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let other_load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional::<Object>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                other_load,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            result.base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because this load is replaced by another load that has
        // non-truncated uses.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestVtable {
            destroy: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure::call(
            this, asm,
        )
    }
}

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// => Load[Int32]
/// because the other load that is replacing the load is also a truncating load.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // The other load should be replaced by an int32 load.
        let other_load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"other_load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::Int32()".as_ptr(),
                &raw const (*other_load).loaded_rep,
                &MemoryRepresentation::int32(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"other_load->result_rep".as_ptr(),
                c"RegisterRepresentation::Word32()".as_ptr(),
                &raw const (*other_load).result_rep,
                &RegisterRepresentation::word32(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The truncation chains should be eliminated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        439,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"other_truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // The load has been eliminated.
        if !false {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                                TestInstance::get_capture(test, t.live()),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 444, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test.GetCapture(\"load\").IsEmpty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        // The select uses the other load as condition and the second input directly.
        let result: *const SelectOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"other_load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const other_load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_load_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"other_load".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const other_load,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_replaced_by_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_Foldable_ReplacedByOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                410,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest,
                    >::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_replaced_by_other_load_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let other_load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, other_load);
        let other_truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(other_temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    42,
                ),
                other_truncate,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tag_smi_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(result),
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // => Load[Int32]
        // because the other load that is replacing the load is also a truncating load.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestVtable {
            destroy: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure::call(this, asm)
    }
}

/// TruncateInt64ToInt32(
///    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
///        Load[Tagged]))
/// cannot be optimized because the bitcast_tagged_to_word_ptr_for_tag_and_smi_bits has an
/// additional (potentially non-truncating) use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // The load should still be tagged.
        let other_load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"other_load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*other_load).loaded_rep,
                &MemoryRepresentation::any_tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        482,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<RegisterRepresentation, RegisterRepresentation>(
                &raw mut gtest_ar,
                c"other_load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*other_load).result_rep,
                &RegisterRepresentation::tagged(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The truncation chain should still be present.
        let truncate: *const ChangeOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<ChangeOp>(
                &raw mut gtest_ar,
                c"truncate".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const truncate,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        487,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The select's input is unchanged.
        let result: *const SelectOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operation_change_op(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"truncate".as_ptr(),
                &Graph::get_mut(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const truncate,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_bitcast_use_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                463,
            ),
            UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest>>(TestFactoryImplVtable::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_bitcast_use_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>(asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), RegisterRepresentation::tagged(), 0, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, load);
        let truncate: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_word_ptr_to_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<WordWithBits<64>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional_word64(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(truncate),
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    TestInstance::get_parameter::<Object>(asm, 0),
                ),
                temp,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<64>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_word_ptr_to_smi_3(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                result,
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TruncateInt64ToInt32(
        //    bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
        //        Load[Tagged]))
        // cannot be optimized because the bitcast_tagged_to_word_ptr_for_tag_and_smi_bits has an
        // additional (potentially non-truncating) use.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestVtable {
            destroy: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_initializer_list::<RegisterRepresentation>(initializer_list::<RegisterRepresentation> {
                    __begin: &[
                        RegisterRepresentation::tagged(),
                        RegisterRepresentation::tagged(),
                        RegisterRepresentation::word_ptr()
                    ] as *const [RegisterRepresentation; 3]
                        as *const RegisterRepresentation,
                    __size: 3
                }),
                &LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // load1 MUST NOT be eliminated because obj1 may alias obj2 at runtime!
        let load1: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        531,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_indexed_store_invalidates_offset_on_other_object_test_test_info()
{
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"IndexedStore_Invalidates_Offset_On_Other_Object".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                498,
            ),
            UniquePtrLateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest,
                        >::new_late_load_elimination_reducer_test_indexed_store_invalidates_offset_on_other_object_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let obj1 = V::<HeapObject>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0));
        let obj2 = V::<HeapObject>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 1));
        let index = TestInstance::get_parameter::<WordWithBits<64>>(asm, 2);
        // Initial load from obj2 at offset 8.
        let offset: i32 = 8;
        let rep = MemoryRepresentation { value: memory_representation_enum::INT32 };
        let load0: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, obj2.base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), rep, RegisterRepresentation::word32(), offset, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load0".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        // Indexed store to obj1 (which may alias obj2).
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            obj1.base,
            OptionalOpIndex::from_op_index(index.base),
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                42,
            )
            .base,
            LoadOpKind::tagged_base(),
            rep,
            WriteBarrierKind::NoWriteBarrier,
            /* offset= */ 0,
            2,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        // Second load from obj2 at offset 8.
        let load1: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, obj2.base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), rep, RegisterRepresentation::word32(), offset, 0);
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<WordWithBits<32>>>(InitializerListWord32 {
                __begin: &[load0, load1] as *const [V<WordWithBits<32>>; 2] as *const V<WordWithBits<32>>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_VTABLE: rt::Const<
    (rt::VTable<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestVtable {
        destroy: LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest::destroy,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                TestInstance,
                effects_test = ReducerTest::create_from_graph::<
                    LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure,
                >(
                    this as *mut ReducerTest,
                    2,
                    &LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure {
                        _empty: 0
                    }
                )
            );
            let map_op: *const Operation = {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"map_op".as_ptr(), rt::zeroed!(allocator<i8>));
                CapturedOperation::get(TestInstance::get_capture(effects_test, t.live()))
            };
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Operation::effects(map_op).can_write()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 548, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"map_op->Effects().can_write()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = Operation::effects(map_op);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.can_allocate_bit()),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 549, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"map_op->Effects().can_allocate".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let set_op: *const Operation = {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"set_op".as_ptr(), rt::zeroed!(allocator<i8>));
                CapturedOperation::get(TestInstance::get_capture(effects_test, t.live()))
            };
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Operation::effects(set_op).can_write()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 552, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"set_op->Effects().can_write()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = Operation::effects(set_op);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.can_allocate_bit()),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 553, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"set_op->Effects().can_allocate".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let int32_op: *const Operation = {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"int32_op".as_ptr(), rt::zeroed!(allocator<i8>));
                CapturedOperation::get(TestInstance::get_capture(effects_test, t.live()))
            };
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Operation::effects(int32_op).can_write()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 556, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"int32_op->Effects().can_write()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = Operation::effects(int32_op);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.can_allocate_bit()),
                            expected_result: false,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 557, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"int32_op->Effects().can_allocate".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = Operation::effects(int32_op);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.produces.load_heap_memory()),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 558, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"int32_op->Effects().produces.load_heap_memory".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"AccessBuilder::ForConsStringFirst().offset".as_ptr(),
                c"AccessBuilder::ForThinStringActual().offset".as_ptr(),
                &AccessBuilder::for_cons_string_first().offset,
                &AccessBuilder::for_thin_string_actual().offset,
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
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2,
            >(
                this as *mut ReducerTest,
                3,
                &LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 {
                    _empty: 0
                }
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // The load from the escaped ConsString must NOT be replaced with `first0`.
        let escaped_load: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"escaped_load".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"escaped_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const escaped_load,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Non-escaping allocations remain eligible for load elimination.
        if !false {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), c"local_load".as_ptr(), rt::zeroed!(allocator<i8>));
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                                TestInstance::get_capture(test, t.live()),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size: 82, _of: std::marker::PhantomData }, 605, <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test.GetCapture(\"local_load\").IsEmpty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }));
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_late_load_elimination_reducer_test_find_ordered_hash_entry_invalidates_string_first_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"FindOrderedHashEntry_Invalidates_String_First_Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            get_type_id_late_load_elimination_reducer_test(),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                535,
            ),
            UniquePtrLateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest>>(TestFactoryImplVtable::<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest>::new_late_load_elimination_reducer_test_find_ordered_hash_entry_invalidates_string_first_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let table = TestInstance::get_parameter::<Object>(asm, 0);
        let key = V::<Smi>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 1));
        let map_op: V<Smi> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::find_ordered_hash_map_entry(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                table,
                key,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"map_op".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Smi>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let set_op: V<Smi> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::find_ordered_hash_set_entry(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                table,
                key,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"set_op".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Smi>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let int32_op: V<WordWithBits<64>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::find_ordered_hash_map_entry_for_int32_key(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, table, AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, 0)).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"int32_op".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<64>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<OpIndex>(initializer_list::<OpIndex> {
                __begin: &[map_op.base, set_op.base, int32_op.base] as *const [OpIndex; 3] as *const OpIndex,
                __size: 3,
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let table = TestInstance::get_parameter::<Object>(asm, 0);
        let first0 = V::<String>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 1));
        let first1 = V::<String>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 2));
        let mut escaped_alloc = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::allocate::<ConsString>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord64::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_ptr_constant(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    size_of::<ConsString>(),
                ),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::initialize_field_field_access::<ConsString>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            &raw mut escaped_alloc,
            &AccessBuilder::for_cons_string_first(),
            V::<Any>::from_v_string(first0),
        );
        let escaped_str =
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::finish_initialization::<ConsString>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                &raw mut escaped_alloc,
            );
        let mut local_alloc = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::allocate::<ConsString>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord64::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_ptr_constant(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    size_of::<ConsString>(),
                ),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::initialize_field_field_access::<ConsString>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            &raw mut local_alloc,
            &AccessBuilder::for_cons_string_first(),
            V::<Any>::from_v_string(first1),
        );
        let local_str =
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::finish_initialization::<ConsString>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                &raw mut local_alloc,
            );
        let entry = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::call_builtin_context::<
            531,
            { FindOrderedHashEntry::<531>::FUNCTION },
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::context(asm),
            &FindOrderedHashEntryArguments::<531> { table, key: V::<Object>::from_v_cons_string(escaped_str) },
        );
        // String::MakeThin overwrites ConsString::first with ThinString::actual.
        let escaped_load: V<String> = {
            let mut t = rt::room!(FieldAccess);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_field::<String>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<Object>::from_v_cons_string(escaped_str),
                {
                    t = AccessBuilder::for_thin_string_actual();
                    &raw const t
                },
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"escaped_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
            V::<String>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let local_load: V<String> = {
            let mut t = rt::room!(FieldAccess);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_field::<String>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<Object>::from_v_cons_string(local_str),
                {
                    t = AccessBuilder::for_cons_string_first();
                    &raw const t
                },
            )
            .base;
            TestInstance::capture_helper_for_macro(t_3.p(), asm, {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"local_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            V::<String>::from_op_index(CaptureHelper::assign(t_3.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<OpIndex>(initializer_list::<OpIndex> {
                __begin: &[entry.base, escaped_load.base, local_load.base] as *const [OpIndex; 3] as *const OpIndex,
                __size: 3,
            }),
        );
    }
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
}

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

pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_VTABLE:
    rt::Const<(rt::VTable<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestVtable {
            destroy: LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest::destroy,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure::call(this, asm)
    }
}

impl call_runtime_unittest::Call
    for LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest {
    pub base: LateLoadEliminationReducerTest,
    pub flag_wasm_shared: FlagScope<bool>,
}

impl WasmLateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::destroy(&raw mut (*this).flag_wasm_shared);
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::construct(&raw mut (*this).flag_wasm_shared, &raw mut (*V8_FLAGS.p()).wasm_shared, true);
    }
}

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

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTestVtable {
        destroy: WasmLateLoadEliminationReducerTest::destroy,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure { _empty: 0 },
                /* is_wasm */ true
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // Baseline: load elimination occurs.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        644,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_trivially_eliminated_load_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmTriviallyEliminatedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    622,
                );
                t_2.live()
            },
            get_type_id_wasm_late_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                622,
            ),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                622,
            ),
            UniquePtrWasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest>>(TestFactoryImplVtable::<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest>::new_wasm_late_load_elimination_reducer_test_wasm_trivially_eliminated_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load =
            WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosureTestInstance { asm };
        let load0 = WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosureTestInstance::call(
            &raw const make_load,
        );
        let load1: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosureTestInstance::call(
                &raw const make_load,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        // Make sure to keep both loads alive.
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<WordWithBits<32>>>(InitializerListWord32 {
                __begin: &[load0, load1] as *const [V<WordWithBits<32>>; 2] as *const V<WordWithBits<32>>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call((*this).asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>((*this).asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::int32(), RegisterRepresentation::word32(), 4, 0))
    }
}

impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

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

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestVtable {
        destroy: WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest::destroy,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure { _empty: 0 },
                /* is_wasm */ true
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        let load1: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        // No load elimination for atomics.
        // TODO(manoskouk): Improve this.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_atomics_no_elimination_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmAtomicsNoElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    647,
                );
                t_2.live()
            },
            get_type_id_wasm_late_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                647,
            ),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                647,
            ),
            UniquePtrWasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest>>(TestFactoryImplVtable::<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest>::new_wasm_late_load_elimination_reducer_test_wasm_atomics_no_elimination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load =
            WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosureTestInstance { asm };
        let load0 = WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosureTestInstance::call(
            &raw const make_load,
        );
        let load1: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosureTestInstance::call(
                &raw const make_load,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<WordWithBits<32>>>(InitializerListWord32 {
                __begin: &[load0, load1] as *const [V<WordWithBits<32>>; 2] as *const V<WordWithBits<32>>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call((*this).asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>((*this).asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base().atomic(), MemoryRepresentation::int32(), RegisterRepresentation::word32(), 4, 0))
    }
}

impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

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

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestVtable {
        destroy: WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest::destroy,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure { _empty: 0 },
                /* is_wasm */ true
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        // Baseline: load elimination happens if there exists an intervening store.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        701,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_non_atomic_store_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmInterveningNonAtomicStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    672,
                );
                t_2.live()
            },
            get_type_id_wasm_late_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                672,
            ),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                672,
            ),
            UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest>>(TestFactoryImplVtable::<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_non_atomic_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load =
            WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosureTestInstance { asm };
        let load0 =
            WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosureTestInstance::call(
                &raw const make_load,
            );
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::finish_initialization::<HeapObject>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            &mut AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::allocate::<HeapObject>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_ptr_constant(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        16,
                    ),
                ),
                AllocationType::SharedOld,
                AllocationAlignment::TaggedAligned,
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            fresh.base,
            OptionalOpIndex::new(),
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                1,
            )
            .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let load1: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosureTestInstance::call(
                    &raw const make_load,
                )
                .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<WordWithBits<32>>>(InitializerListWord32 {
                __begin: &[load0, load1] as *const [V<WordWithBits<32>>; 2] as *const V<WordWithBits<32>>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call((*this).asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>((*this).asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::int32(), RegisterRepresentation::word32(), 4, 0))
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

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

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestVtable {
        destroy: WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest::destroy,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call
    for WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure { _empty: 0 },
                /* is_wasm */ true
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        let load1: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        // No load elimination if there exists an intervening atomic store.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_store_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmInterveningAtomicStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            get_type_id_wasm_late_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                704,
            ),
            UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest>>(TestFactoryImplVtable::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load =
            WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosureTestInstance { asm };
        let load0 = WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosureTestInstance::call(
            &raw const make_load,
        );
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::finish_initialization::<HeapObject>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            &mut AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::allocate::<HeapObject>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_ptr_constant(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        16,
                    ),
                ),
                AllocationType::SharedOld,
                AllocationAlignment::TaggedAligned,
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index_atomic_memory_order(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            fresh.base,
            OptionalOpIndex::new(),
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                1,
            )
            .base,
            LoadOpKind::tagged_base().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let load1: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosureTestInstance::call(
                &raw const make_load,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<WordWithBits<32>>>(InitializerListWord32 {
                __begin: &[load0, load1] as *const [V<WordWithBits<32>>; 2] as *const V<WordWithBits<32>>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call((*this).asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>((*this).asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::int32(), RegisterRepresentation::word32(), 4, 0))
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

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

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestVtable {
        destroy: WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest::destroy,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure { _empty: 0 },
                /* is_wasm */ true
            )
        );
        TestInstance::run_late_load_elimination_reducer(test);
        let load1: *const LoadOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(test, t.live())
        };
        // No load elimination if there exists an intervening atomic load.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<LoadOp>(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_load_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLateLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmInterveningAtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    739,
                );
                t_2.live()
            },
            get_type_id_wasm_late_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                739,
            ),
            SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                739,
            ),
            UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest>>(TestFactoryImplVtable::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load =
            WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosureTestInstance { asm };
        let load0 = WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosureTestInstance::call(
            &raw const make_load,
        );
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::finish_initialization::<HeapObject>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            &mut AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::allocate::<HeapObject>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_ptr_constant(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        16,
                    ),
                ),
                AllocationType::SharedOld,
                AllocationAlignment::TaggedAligned,
            ),
        );
        let intervening = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::load_optional_op_index_register_representation(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            fresh.base,
            OptionalOpIndex::new(),
            LoadOpKind::tagged_base().atomic(),
            MemoryRepresentation::int32(),
            RegisterRepresentation::word32(),
            8,
            0,
        ));
        let load1: V<WordWithBits<32>> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosureTestInstance::call(
                &raw const make_load,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<32>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<WordWithBits<32>>>(InitializerListWord32 {
                __begin: &[load0, intervening, load1] as *const [V<WordWithBits<32>>; 3] as *const V<WordWithBits<32>>,
                __size: 3,
            })
            .to_op_index_vector(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_optional_op_index_register_representation(&raw mut (*TestInstance::call((*this).asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, TestInstance::get_parameter::<Object>((*this).asm, 0).base, OptionalOpIndex::new(), LoadOpKind::tagged_base(), MemoryRepresentation::int32(), RegisterRepresentation::word32(), 4, 0))
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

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

pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestVtable {
        destroy: WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest::destroy,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest {
    pub base: ReducerTest,
    pub flag_load_elimination: FlagScope<bool>,
    pub flag_wasm_shared: FlagScope<bool>,
    pub module: UniquePtrWasmModule,
}

impl WasmLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrWasmModule::destroy_2::<()>(&raw mut (*this).module);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_wasm_shared);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_load_elimination);
        ReducerTest::destroy(this as *mut ReducerTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ReducerTest) = rt::zeroed!(ReducerTest);
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::construct(
            &raw mut (*this).flag_load_elimination,
            &raw mut (*V8_FLAGS.p()).turboshaft_wasm_load_elimination,
            true,
        );
        FlagScope::<bool>::construct(&raw mut (*this).flag_wasm_shared, &raw mut (*V8_FLAGS.p()).wasm_shared, true);
        (*this).module = UniquePtrWasmModule::new();
    }

    #[inline]
    pub unsafe fn setup_module(this: *mut Self, shared: StrongAlias<SharedFlagTag, bool>) -> *mut StructType {
        let p = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
        WasmModule::construct(p);
        UniquePtrWasmModule::reset::<()>(&raw mut (*this).module, p);
        let mut type_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            /* field_count */ 2,
            /* is_descriptor */ false,
            shared,
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut type_builder, WASM_I32.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut type_builder, WASM_I32.to_value_type(), true, 0);
        let type_ =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut type_builder, ComputeOffsets::ComputeOffsets);
        WasmModule::add_struct_type_for_testing((*this).module.arrow(), type_, NO_SUPER_TYPE, true, shared);
        type_
    }

    #[inline]
    pub unsafe fn make_struct_get(
        asm: *mut TestInstance,
        struct_type: *mut StructType,
        memory_order: optional<u8>,
    ) -> V<Any> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_get(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            true,
            CheckForNull::WithNullCheck,
            memory_order,
        )
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoadEliminationReducerTestVtable {
            destroy: WasmLoadEliminationReducerTest::destroy,
            delete: |p0| unsafe {
                WasmLoadEliminationReducerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure { struct_type },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(true),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        // Baseline: Load elimination happens.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_trivially_eliminated_struct_get_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmTriviallyEliminatedStructGet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    809,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                809,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                809,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest>::new_wasm_load_elimination_reducer_test_wasm_trivially_eliminated_struct_get_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let get1: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get0, get1] as *const [V<Any>; 2] as *const V<Any>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestVtable {
        destroy: WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest::destroy,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure { struct_type },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(true),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        let get1: *const StructGetOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(test, t.live())
        };
        // No load elimination for atomics.
        // TODO(manoskouk): Improve this.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<StructGetOp>(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_atomic_struct_get_no_elimination_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmAtomicStructGetNoElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    831,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                831,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                831,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest>::new_wasm_load_elimination_reducer_test_wasm_atomic_struct_get_no_elimination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(
            asm,
            (*this).struct_type,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
        );
        let get1: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = WasmLoadEliminationReducerTest::make_struct_get(
                asm,
                (*this).struct_type,
                optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get0, get1] as *const [V<Any>; 2] as *const V<Any>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestVtable {
        destroy: WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest::destroy,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call for WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
                    struct_type
                },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(true),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        let get1: *const StructGetOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(test, t.live())
        };
        // No load elimination for an intervening atomic struct_set.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<StructGetOp>(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        887,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_struct_set_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmStructGetInterveningAtomicStructSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    858,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                858,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                858,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest,
                        >::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_struct_set_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get1: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get0, get1] as *const [V<Any>; 2] as *const V<Any>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestVtable {
        destroy: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest::destroy,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        rt::object!(TestInstance, test = ReducerTest::create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure>(this as *mut ReducerTest, 1, &WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure { struct_type }, (*this).base.module.get(), Signature::<ValueType>::build::<Zone>(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), initializer_list::<ValueType> { __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2] as *const ValueType, __size: 2 }, initializer_list::<ValueType> { __begin: &[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, StrongAlias::<SharedFlagTag, bool>::from_move(false), RefTypeKind::Struct)] as *const [ValueType; 1] as *const ValueType, __size: 1 })));
        TestInstance::run_wasm_load_elimination_reducer(test);
        // Load elimination for non-shared struct happens.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_non_shared_struct_intervening_atomic_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WasmStructGetOnNonSharedStructInterveningAtomicStructSet".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 891);
            t_2.live()
        }, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 891), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 891), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_non_shared_struct_intervening_atomic_struct_set_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            1,
            CheckForNull::WithNullCheck,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get1: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get0, get1] as *const [V<Any>; 2] as *const V<Any>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
                    struct_type
                },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        // Load elimination happens because `fresh` is non-aliasing.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        951,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_struct_set_on_fresh_struct_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmStructGetInterveningStructSetOnFreshStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    923,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                923,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                923,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_struct_set_on_fresh_struct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let get1: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get0, get1] as *const [V<Any>; 2] as *const V<Any>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_VTABLE:
    rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestVtable {
            destroy: WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest::destroy,
            delete: |p0| unsafe {
                WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
        WasmModule::construct(p);
        UniquePtrWasmModule::reset::<()>(&raw mut (*this).base.module, p);
        let mut super_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            /* field_count */ 1,
            /* is_descriptor */ false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut super_builder, WASM_I32.to_value_type(), true, 0);
        let super_type =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut super_builder, ComputeOffsets::ComputeOffsets);
        WasmModule::add_struct_type_for_testing(
            (*this).base.module.arrow(),
            super_type,
            NO_SUPER_TYPE,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let mut sub_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            /* field_count */ 1,
            /* is_descriptor */ false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut sub_builder, WASM_I32.to_value_type(), true, 0);
        let sub_type =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut sub_builder, ComputeOffsets::ComputeOffsets);
        WasmModule::add_struct_type_for_testing(
            (*this).base.module.arrow(),
            sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            true,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
                    super_type,
                    sub_type
                },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 1 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        // The supertype struct_set must invalidate the subtype entry on `fresh`.
        let get: *const StructGetOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<StructGetOp>(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1004,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_after_supertype_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmStructGetOnFreshStructAfterSupertypeStructSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                955,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_after_supertype_struct_set_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
    pub super_type: *mut StructType,
    pub sub_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    10,
                ),
            ),
            (*this).sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    20,
                ),
            ),
            (*this).super_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_get(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
                (*this).sub_type,
                ModuleTypeIndex { base: TypeIndex { index: 1 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get] as *const [V<Any>; 1] as *const V<Any>,
                __size: 1,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_VTABLE:
    rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestVtable {
            destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest::destroy,
            delete: |p0| unsafe {
                WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        rt::object!(TestInstance, test = ReducerTest::create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure>(this as *mut ReducerTest, 1, &WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure { struct_type }, (*this).base.module.get(), Signature::<ValueType>::build::<Zone>(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), initializer_list::<ValueType> { __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType, __size: 1 }, initializer_list::<ValueType> { __begin: &[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, StrongAlias::<SharedFlagTag, bool>::from_move(false), RefTypeKind::Struct)] as *const [ValueType; 1] as *const ValueType, __size: 1 })));
        TestInstance::run_wasm_load_elimination_reducer(test);
        // The atomic struct_set must invalidate the entry on `fresh`.
        let get: *const StructGetOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<StructGetOp>(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1041,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_non_shared_struct_after_atomic_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1008);
            t_2.live()
        }, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1008), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1008), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_non_shared_struct_after_atomic_struct_set_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    10,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    20,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_get(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get] as *const [V<Any>; 1] as *const V<Any>,
                __size: 1,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let mut global: WasmGlobal = {
            let mut v = rt::room!(WasmGlobal);
            v.type_ = ValueType::ref_null_module_type_index(
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                RefTypeKind::Struct,
            );
            v.mutability = true;
            v.init = ConstantExpression::new();
            *v.index_in_buffer() = 0;
            v.shared = StrongAlias::<SharedFlagTag, bool>::from_move(false);
            v.imported = false;
            v.exported = false;
            v.initializer_ends_with_struct_new = false;
            v
        };
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
                    struct_type,
                    global: &raw mut global
                },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        // `fresh` escaped via `assert_not_null`, `WasmTypeAnnotation`, and
        // `wasm_type_cast` into `global_set`, so the `struct_set` must invalidate its
        // field.
        let get: *const StructGetOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<StructGetOp>(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_escaped_via_assert_not_null_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmStructGetOnFreshStructEscapedViaAssertNotNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1045,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1045,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1045,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_escaped_via_assert_not_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
    pub struct_type: *mut StructType,
    pub global: *mut WasmGlobal,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    10,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let nullable_struct_ref = ValueType::ref_null_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
        );
        let struct_ref = ValueType::ref_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
        );
        let non_null = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::assert_not_null(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Object>::from_v_wasm_struct(fresh),
            nullable_struct_ref,
            trap_id::TRAP_NULL_DEREFERENCE,
        );
        let annotated = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::annotate_wasm_type::<Object>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            non_null,
            struct_ref,
        );
        let casted = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_type_cast(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            annotated,
            OptionalV::<Map>::from_v(V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::global_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<WasmTrustedInstanceData>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            V::<Any>::from_v_object(casted),
            (*this).global,
        );
        // A struct_set on an arbitrary struct can now alias `fresh`.
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    20,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_get(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get] as *const [V<Any>; 1] as *const V<Any>,
                __size: 1,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_module::<
                WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
                    struct_type
                },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type(), WASM_I32.to_value_type()]
                            as *const [ValueType; 3] as *const ValueType,
                        __size: 3
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        // Load elimination happens because `fresh` remains non-aliasing.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(
                            TestInstance::get_capture(test, t.live()),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        1155,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_with_type_cast_and_annotation_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmStructGetOnFreshStructWithTypeCastAndAnnotation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1104,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1104,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1104,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_with_type_cast_and_annotation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let nullable_struct_ref = ValueType::ref_null_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
        );
        let struct_ref = ValueType::ref_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
        );
        let fresh = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_allocate_struct(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::from_v_wasm_struct(fresh),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    10,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let is_null = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::is_null(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Object>::from_v_wasm_struct(fresh),
            nullable_struct_ref,
        );
        let type_check = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_type_check(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Object>::from_v_wasm_struct(fresh),
            OptionalV::<Map>::from_v(V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        let annotated = V::<Object>::from_v_wasm_struct(
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::annotate_wasm_type::<WasmStruct>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                fresh,
                struct_ref,
            ),
        );
        let casted = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::wasm_type_cast(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            annotated,
            OptionalV::<Map>::from_v(V::<Map>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        // A struct_set on another struct must not invalidate `fresh` because
        // `IsNull`, `wasm_type_check`, `WasmTypeAnnotation`, and `wasm_type_cast`
        // do not create escaping aliases.
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_set(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionWasmCustomMap>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    20,
                ),
            ),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::struct_get(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionWasmCustomMap>::cast::<Object>(casted),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[
                    V::<Any>::from_v_word32_word_with_bits(is_null),
                    V::<Any>::from_v_word32_word_with_bits(type_check),
                    get,
                ] as *const [V<Any>; 3] as *const V<Any>,
                __size: 3,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl call_runtime_unittest::Call
    for WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure::call(
            this, asm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    pub base: WasmLoadEliminationReducerTest,
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation_test_body_closure_2(
                this as *mut ReducerTest,
                vector_of_initializer_list::<RegisterRepresentation>(initializer_list::<RegisterRepresentation> {
                    __begin: &[RegisterRepresentation::tagged(), RegisterRepresentation::word_ptr()]
                        as *const [RegisterRepresentation; 2]
                        as *const RegisterRepresentation,
                    __size: 2
                }),
                &WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure { struct_type },
                (*this).base.module.get(),
                Signature::<ValueType>::build::<Zone>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ValueType::ref_module_type_index(
                            ModuleTypeIndex { base: TypeIndex { index: 0 } },
                            StrongAlias::<SharedFlagTag, bool>::from_move(true),
                            RefTypeKind::Struct
                        )] as *const [ValueType; 1] as *const ValueType,
                        __size: 1
                    }
                )
            )
        );
        TestInstance::run_wasm_load_elimination_reducer(test);
        let get1: *const StructGetOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(test, t.live())
        };
        // No load elimination for an intervening atomic Store.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<StructGetOp>(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_store_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoadEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WasmStructGetInterveningAtomicStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1158,
                );
                t_2.live()
            },
            get_type_id_wasm_load_elimination_reducer_test(),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1158,
            ),
            SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1158,
            ),
            UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest>>(TestFactoryImplVtable::<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index_atomic_memory_order(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<WordWithBits<64>>(asm, 1).base,
            OptionalOpIndex::new(),
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                1,
            )
            .base,
            LoadOpKind::raw_aligned().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let get1: V<Any> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                <basic_string<i8>>::construct_with_s(t.p(), c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0,
            ),
            vector_of_initializer_list::<V<Any>>(initializer_list::<V<Any>> {
                __begin: &[get0, get1] as *const [V<Any>; 2] as *const V<Any>,
                __size: 2,
            })
            .to_op_index_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
}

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

pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestVtable {
        destroy: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest::destroy,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure::call(this, asm)
    }
}
