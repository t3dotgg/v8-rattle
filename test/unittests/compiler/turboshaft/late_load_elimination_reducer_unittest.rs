// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc

use crate::src::compiler::turboshaft::index::V;
use crate::src::compiler::turboshaft::representations::WordRepresentation;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::wasm_module::WasmGlobal;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, Test, TestInfo, expect_true_4};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
use crate::test_::unittests::compiler::turboshaft::reducer_test::{
    Call, Call_2, CaptureHelper, CapturedOperation, ReducerTest, TestInstance,
};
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
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{cmp_helper_ne, cmp_helper_ne_ptr_mutrtcvoid};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::HEAP_OBJECT_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_meta_programming::list::List1GraphEmitter;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::vector_of_initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::signature::FunctionSig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::access_builder::AccessBuilder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::{AssemblerData, EmitProjectionReducer};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::Graph;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{
    Any, OptionalOpIndex, Untagged, VTraitsWord32, VTraitsWord64, Word32, Word64, WordWithBits,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, LoadOp, LoadOpKind, OpEffects, Operation, OperationT, ReturnOp, SelectOp, StructGetOp, TaggedBitcastOp,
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
impl LateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE);
        FlagScope::destroy(&raw mut (*this).flag_load_elimination);
        ReducerTest::destroy(this as *mut ReducerTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ReducerTest) = rt::zeroed!(ReducerTest);
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE);
        FlagScope::construct(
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
        offset: V<Word64>,
        value: V<Any>,
        memory_rep: MemoryRepresentation,
        write_barrier_kind: WriteBarrierKind,
        initializing_transitioning: bool,
    ) {
        AssemblerOpInterfaceVariableReducer::store_optional_op_index_op_index_2(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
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
        ret: *mut TestInstance,
        this: *mut Self,
        mut store_rep: MemoryRepresentation,
        mut load_rep: MemoryRepresentation,
    ) where
        T: HasRep,
    {
        let mut t = rt::room!([RegisterRepresentation; 2]);
        *(&raw mut t as *mut RegisterRepresentation) = RegisterRepresentation::tagged();
        *(&raw mut t as *mut RegisterRepresentation).add(1) = <T as HasRep>::value().base;
        let parameter_types = initializer_list::<RegisterRepresentation>::of(&raw mut t);
        ReducerTest::create_from_graph_register_representation(
            ret,
            this as *mut ReducerTest,
            vector_of_initializer_list(parameter_types),
            &CreateSimpleStoreLoadTestClosure::<WordWithBits<N>> {
                this_: this,
                store_rep: &raw mut store_rep,
                load_rep: &raw mut load_rep,
                _of: PhantomData,
            },
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateSimpleStoreLoadTestClosure<T> {
    pub this_: *mut LateLoadEliminationReducerTest,
    pub store_rep: *mut MemoryRepresentation,
    pub load_rep: *mut MemoryRepresentation,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> CreateSimpleStoreLoadTestClosure<WordWithBits<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let object = V::<HeapObject>::cast(TestInstance::get_parameter::<Object>(asm, 0));
        let offset = AssemblerOpInterfaceVariableReducer::word_ptr_constant::<(), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            5,
        );
        let value: V<WordWithBits<N>> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = TestInstance::get_parameter::<WordWithBits<N>>(asm, 1).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<WordWithBits<N>>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        LateLoadEliminationReducerTest::store_to_object(
            (*this).this_,
            asm,
            object,
            offset,
            V::from_v(value),
            *(*this).store_rep,
            WriteBarrierKind::NoWriteBarrier,
            false,
        );
        let load: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a =
                LateLoadEliminationReducerTest::load_from_object((*this).this_, asm, object, offset, *(*this).load_rep)
                    .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load.base,
        );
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

pub trait HasRep: Sized {
    unsafe fn value() -> WordRepresentation;
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_2 for CreateSimpleStoreLoadTestClosure<WordWithBits<N>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        CreateSimpleStoreLoadTestClosure::<WordWithBits<N>>::call(this, asm)
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = LateLoadEliminationReducerTest::create_simple_store_load_test::<VTraitsWord32, 32>(
                this as *mut LateLoadEliminationReducerTest,
                MemoryRepresentation::int32(),
                MemoryRepresentation::int32()
            )
        );
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
            TestInstance::graph(test),
            Graph::last_operation(TestInstance::graph(test)),
        )) as *const ReturnOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret".as_ptr(),
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare::<u32, _>(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        ),
                        ret_val
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        97,
                        string::to_basic_string_view({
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        98,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Store_Int32_Load_Int32".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 84)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 84), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 84), UniquePtrLateLoadEliminationReducerTestStoreInt32LoadInt32Test::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestStoreInt32LoadInt32Test>(TestFactoryImpl::<LateLoadEliminationReducerTestStoreInt32LoadInt32Test>::new_late_load_elimination_reducer_test_store_int32_load_int32_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt32LoadInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT32_LOAD_INT32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = LateLoadEliminationReducerTest::create_simple_store_load_test::<VTraitsWord64, 64>(
                this as *mut LateLoadEliminationReducerTest,
                MemoryRepresentation::int64(),
                MemoryRepresentation::int64()
            )
        );
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
            TestInstance::graph(test),
            Graph::last_operation(TestInstance::graph(test)),
        )) as *const ReturnOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret".as_ptr(),
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare::<u32, _>(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        ),
                        ret_val
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        114,
                        string::to_basic_string_view({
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        115,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_store_int64_load_int64_test_test_info() {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Store_Int64_Load_Int64".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 101)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 101), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 101), UniquePtrLateLoadEliminationReducerTestStoreInt64LoadInt64Test::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestStoreInt64LoadInt64Test>(TestFactoryImpl::<LateLoadEliminationReducerTestStoreInt64LoadInt64Test>::new_late_load_elimination_reducer_test_store_int64_load_int64_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestStoreInt64LoadInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_STORE_INT64_LOAD_INT64_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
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
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // Load should have been replaced by an int32 load.
        let load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        206,
                        string::to_basic_string_view({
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
        let result = TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_test_test_info() {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_Foldable".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 183)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 183), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 183), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTest>::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_TEST_VTABLE);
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // Load should still be tagged.
        let load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        243,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_use_test_test_info()
{
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_NonFoldable_AdditionalUse".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 222)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 222), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 222), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_use_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_USE_TEST_VTABLE);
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // Load should still be tagged.
        let load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        281,
                        string::to_basic_string_view({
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
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                            TestInstance::get_capture(
                                test,
                                &rt::scoped(string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            285,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.GetCapture(\"other_load\").IsEmpty()".as_ptr(),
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
        // The select's input is the first load.
        let result = TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replacing_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 255)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 255), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 255), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replacing_other_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE
        );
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // Load should have been replaced by an int32 load.
        let load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        332,
                        string::to_basic_string_view({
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        333,
                        string::to_basic_string_view({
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
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                            TestInstance::get_capture(
                                test,
                                &rt::scoped(string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            337,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.GetCapture(\"other_load\").IsEmpty()".as_ptr(),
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
        // The select uses the load as condition and the second input directly.
        let result = TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_replacing_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_Foldable_ReplacingOtherLoad".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 304)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 304), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 304), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_replacing_other_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACING_OTHER_LOAD_TEST_VTABLE
        );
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // The other load should still be tagged.
        let other_load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
        let truncate = TestInstance::get_captured_as::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"truncate".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const truncate,
                &ptr::null_mut::<rt::c_void>(),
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
        let bitcast = Operation::cast_mut::<TaggedBitcastOp>(Graph::get_mut(
            TestInstance::graph(test),
            ChangeOp::input::<Untagged>(truncate).base,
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
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                            TestInstance::get_capture(
                                test,
                                &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            391,
                            string::to_basic_string_view({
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
        // The select's input is unchanged.
        let result = TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replaced_by_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 356)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 356), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 356), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_replaced_by_other_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE
        );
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // The other load should be replaced by an int32 load.
        let other_load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        439,
                        string::to_basic_string_view({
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        440,
                        string::to_basic_string_view({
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
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                            TestInstance::get_capture(
                                test,
                                &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            444,
                            string::to_basic_string_view({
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
        // The select uses the other load as condition and the second input directly.
        let result = TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_foldable_replaced_by_other_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_Foldable_ReplacedByOtherLoad".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 410)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 410), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 410), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTest>::new_late_load_elimination_reducer_test_int32_truncated_load_foldable_replaced_by_other_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_FOLDABLE_REPLACED_BY_OTHER_LOAD_TEST_VTABLE
        );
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // The load should still be tagged.
        let other_load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &ptr::null_mut::<rt::c_void>(),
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
            EqHelper::compare_memory_representation(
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
            EqHelper::compare(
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
        let truncate = TestInstance::get_captured_as::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"truncate".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const truncate,
                &ptr::null_mut::<rt::c_void>(),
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
        let result = TestInstance::get_captured_as::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_bitcast_use_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 463)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 463), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 463), UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest>(TestFactoryImpl::<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTest>::new_late_load_elimination_reducer_test_int32_truncated_load_non_foldable_additional_bitcast_use_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_INT32_TRUNCATED_LOAD_NON_FOLDABLE_ADDITIONAL_BITCAST_USE_TEST_VTABLE
        );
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_initializer_list(initializer_list::of(&[
                    RegisterRepresentation::tagged(),
                    RegisterRepresentation::tagged(),
                    RegisterRepresentation::word_ptr()
                ])),
                &LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // load1 MUST NOT be eliminated because obj1 may alias obj2 at runtime!
        let load1 = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_indexed_store_invalidates_offset_on_other_object_test_test_info()
{
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IndexedStore_Invalidates_Offset_On_Other_Object".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 498)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 498), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 498), UniquePtrLateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest>(TestFactoryImpl::<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTest>::new_late_load_elimination_reducer_test_indexed_store_invalidates_offset_on_other_object_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LATE_LOAD_ELIMINATION_REDUCER_TEST_INDEXED_STORE_INVALIDATES_OFFSET_ON_OTHER_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure as Call_2: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest {
    pub base: LateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
            let map_op = CapturedOperation::get(TestInstance::get_capture(
                effects_test,
                &rt::scoped(string::with_value(c"map_op".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            ));
            expect_true_4!(
                t,
                Operation::effects(map_op).can_write(),
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                c"map_op->Effects().can_write()"
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(OpEffects);
                        t = Operation::effects(map_op);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(t.can_allocate_bit()),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            549,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map_op->Effects().can_allocate".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let set_op = CapturedOperation::get(TestInstance::get_capture(
                effects_test,
                &rt::scoped(string::with_value(c"set_op".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(Operation::effects(set_op).can_write()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            552,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"set_op->Effects().can_write()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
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
                            assertion_result: AssertionResult::from_bool_2(t.can_allocate_bit()),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            553,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"set_op->Effects().can_allocate".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let int32_op = CapturedOperation::get(TestInstance::get_capture(
                effects_test,
                &rt::scoped(string::with_value(c"int32_op".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(Operation::effects(int32_op).can_write()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            556,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"int32_op->Effects().can_write()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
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
                            assertion_result: AssertionResult::from_bool_2(t.can_allocate_bit()),
                            expected_result: false,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            557,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"int32_op->Effects().can_allocate".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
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
                            assertion_result: AssertionResult::from_bool_2(t.produces.load_heap_memory()),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            558,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"int32_op->Effects().produces.load_heap_memory".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // The load from the escaped ConsString must NOT be replaced with `first0`.
        let escaped_load = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"escaped_load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"escaped_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const escaped_load,
                &ptr::null_mut::<rt::c_void>(),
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
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                            TestInstance::get_capture(
                                test,
                                &rt::scoped(string::with_value(c"local_load".as_ptr(), rt::zeroed!(allocator<i8>))).0
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                            ),
                            605,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.GetCapture(\"local_load\").IsEmpty()".as_ptr(),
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
}

#[cfg(feature = "unittests")]
pub static LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_late_load_elimination_reducer_test_find_ordered_hash_entry_invalidates_string_first_load_test_test_info()
 {
    *LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FindOrderedHashEntry_Invalidates_String_First_Load".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 535)).0, get_type_id_late_load_elimination_reducer_test(), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 535), SuiteApiResolver::<LateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 535), UniquePtrLateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrLateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest>(TestFactoryImpl::<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTest>::new_late_load_elimination_reducer_test_find_ordered_hash_entry_invalidates_string_first_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            LATE_LOAD_ELIMINATION_REDUCER_TEST_FIND_ORDERED_HASH_ENTRY_INVALIDATES_STRING_FIRST_LOAD_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest {
    pub base: LateLoadEliminationReducerTest,
    pub flag_wasm_shared: FlagScope<bool>,
}

#[cfg(feature = "unittests")]
impl WasmLateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE);
        FlagScope::destroy(&raw mut (*this).flag_wasm_shared);
        LateLoadEliminationReducerTest::destroy(this as *mut LateLoadEliminationReducerTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateLoadEliminationReducerTest::construct(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_VTABLE);
        FlagScope::construct(&raw mut (*this).flag_wasm_shared, &raw mut (*V8_FLAGS.p()).wasm_shared, true);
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // Baseline: load elimination occurs.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        644,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_trivially_eliminated_load_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmTriviallyEliminatedLoad".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 622)).0, get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 622), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 622), UniquePtrWasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTest>::new_wasm_late_load_elimination_reducer_test_wasm_trivially_eliminated_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        let load1 = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No load elimination for atomics.
        // TODO(manoskouk): Improve this.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_atomics_no_elimination_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmAtomicsNoElimination".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 647)).0, get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 647), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 647), UniquePtrWasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTest>::new_wasm_late_load_elimination_reducer_test_wasm_atomics_no_elimination_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMICS_NO_ELIMINATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        // Baseline: load elimination happens if there exists an intervening store.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        701,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_non_atomic_store_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmInterveningNonAtomicStore".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 672)).0, get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 672), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 672), UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_non_atomic_store_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_NON_ATOMIC_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        let load1 = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No load elimination if there exists an intervening atomic store.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_store_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmInterveningAtomicStore".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 704)).0, get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 704), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 704), UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_store_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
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
        TestInstance::run_2::<
            AssemblerLateLoadEliminationReducer,
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            _,
            _,
        >(test);
        let load1 = TestInstance::get_captured_as::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No load elimination if there exists an intervening atomic load.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_load_test_test_info() {
    *WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmInterveningAtomicLoad".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 739)).0, get_type_id_wasm_late_load_elimination_reducer_test(), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 739), SuiteApiResolver::<WasmLateLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 739), UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest>(TestFactoryImpl::<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTest>::new_wasm_late_load_elimination_reducer_test_wasm_intervening_atomic_load_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn construct(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::construct(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LATE_LOAD_ELIMINATION_REDUCER_TEST_WASM_INTERVENING_ATOMIC_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::destroy(this as *mut WasmLateLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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
impl WasmLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE);
        unique_ptr::<WasmModule, default_delete<WasmModule>>::destroy_2::<()>(&raw mut (*this).module);
        FlagScope::destroy(&raw mut (*this).flag_wasm_shared);
        FlagScope::destroy(&raw mut (*this).flag_load_elimination);
        ReducerTest::destroy(this as *mut ReducerTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ReducerTest) = rt::zeroed!(ReducerTest);
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_VTABLE);
        FlagScope::construct(
            &raw mut (*this).flag_load_elimination,
            &raw mut (*V8_FLAGS.p()).turboshaft_wasm_load_elimination,
            true,
        );
        FlagScope::construct(&raw mut (*this).flag_wasm_shared, &raw mut (*V8_FLAGS.p()).wasm_shared, true);
        (*this).module = unique_ptr::new();
    }

    #[inline]
    pub unsafe fn setup_module(this: *mut Self, shared: SharedFlag) -> *mut StructType {
        let p = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
        WasmModule::construct(p);
        unique_ptr::<WasmModule, default_delete<WasmModule>>::reset::<()>(&raw mut (*this).module, p);
        let mut type_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            /* field_count */ 2,
            /* is_descriptor */ false,
            shared,
        );
        BuilderImpl::add_field(&raw mut type_builder, WASM_I32.to_value_type(), true, 0);
        BuilderImpl::add_field(&raw mut type_builder, WASM_I32.to_value_type(), true, 0);
        let type_ =
            BuilderImpl::<StructType, ValueType, Zone>::build(&raw mut type_builder, ComputeOffsets::ComputeOffsets);
        WasmModule::add_struct_type_for_testing((*this).module.arrow(), type_, NO_SUPER_TYPE, true, shared);
        type_
    }

    #[inline]
    pub unsafe fn make_struct_get(
        asm: *mut TestInstance,
        struct_type: *mut StructType,
        memory_order: optional<u8>,
    ) -> V<Any> {
        AssemblerOpInterfaceVariableReducer::struct_get(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(true),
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(true),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // Baseline: Load elimination happens.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        828,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_trivially_eliminated_struct_get_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmTriviallyEliminatedStructGet".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 809)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 809), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 809), UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest>::new_wasm_load_elimination_reducer_test_wasm_trivially_eliminated_struct_get_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_TRIVIALLY_ELIMINATED_STRUCT_GET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(true),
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(true),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        let get1 = TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No load elimination for atomics.
        // TODO(manoskouk): Improve this.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_atomic_struct_get_no_elimination_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmAtomicStructGetNoElimination".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 831)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 831), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 831), UniquePtrWasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest>::new_wasm_load_elimination_reducer_test_wasm_atomic_struct_get_no_elimination_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_ATOMIC_STRUCT_GET_NO_ELIMINATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(true),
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(true),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        let get1 = TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No load elimination for an intervening atomic struct_set.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_struct_set_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetInterveningAtomicStructSet".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 858)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 858), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 858), UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_struct_set_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(false),
        );
        rt::object!(TestInstance, test = ReducerTest::create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure>(this as *mut ReducerTest, 1, &WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure { struct_type }, (*this).base.module.get(), FunctionSig::build(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // Load elimination for non-shared struct happens.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        919,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_non_shared_struct_intervening_atomic_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetOnNonSharedStructInterveningAtomicStructSet".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 891)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 891), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 891), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_non_shared_struct_intervening_atomic_struct_set_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_NON_SHARED_STRUCT_INTERVENING_ATOMIC_STRUCT_SET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(false),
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(false),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // Load elimination happens because `fresh` is non-aliasing.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        951,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_struct_set_on_fresh_struct_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetInterveningStructSetOnFreshStruct".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 923)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 923), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 923), UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_struct_set_on_fresh_struct_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_STRUCT_SET_ON_FRESH_STRUCT_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
        WasmModule::construct(p);
        unique_ptr::<WasmModule, default_delete<WasmModule>>::reset::<()>(&raw mut (*this).base.module, p);
        let mut super_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            /* field_count */ 1,
            /* is_descriptor */ false,
            SharedFlag::new(false),
        );
        BuilderImpl::add_field(&raw mut super_builder, WASM_I32.to_value_type(), true, 0);
        let super_type =
            BuilderImpl::<StructType, ValueType, Zone>::build(&raw mut super_builder, ComputeOffsets::ComputeOffsets);
        WasmModule::add_struct_type_for_testing(
            (*this).base.module.arrow(),
            super_type,
            NO_SUPER_TYPE,
            false,
            SharedFlag::new(false),
        );
        let mut sub_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            /* field_count */ 1,
            /* is_descriptor */ false,
            SharedFlag::new(false),
        );
        BuilderImpl::add_field(&raw mut sub_builder, WASM_I32.to_value_type(), true, 0);
        let sub_type =
            BuilderImpl::<StructType, ValueType, Zone>::build(&raw mut sub_builder, ComputeOffsets::ComputeOffsets);
        WasmModule::add_struct_type_for_testing(
            (*this).base.module.arrow(),
            sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            true,
            SharedFlag::new(false),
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 1 } },
                        SharedFlag::new(false),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // The supertype struct_set must invalidate the subtype entry on `fresh`.
        let get = TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_after_supertype_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetOnFreshStructAfterSupertypeStructSet".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 955)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 955), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 955), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_after_supertype_struct_set_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
    pub super_type: *mut StructType,
    pub sub_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_AFTER_SUPERTYPE_STRUCT_SET_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(false),
        );
        rt::object!(TestInstance, test = ReducerTest::create_from_graph_with_module::<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure>(this as *mut ReducerTest, 1, &WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure { struct_type }, (*this).base.module.get(), FunctionSig::build(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::new(false), RefTypeKind::Struct)]))));
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // The atomic struct_set must invalidate the entry on `fresh`.
        let get = TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_non_shared_struct_after_atomic_struct_set_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1008)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1008), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1008), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_non_shared_struct_after_atomic_struct_set_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_NON_SHARED_STRUCT_AFTER_ATOMIC_STRUCT_SET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(false),
        );
        let mut global: WasmGlobal = {
            let mut v = rt::room!(WasmGlobal);
            v.type_ = ValueType::ref_null_module_type_index(
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                SharedFlag::new(false),
                RefTypeKind::Struct,
            );
            v.mutability = true;
            v.init = ConstantExpression::new();
            *v.index_in_buffer() = 0;
            v.shared = SharedFlag::new(false);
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(false),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // `fresh` escaped via `assert_not_null`, `WasmTypeAnnotation`, and
        // `wasm_type_cast` into `global_set`, so the `struct_set` must invalidate its
        // field.
        let get = TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_escaped_via_assert_not_null_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetOnFreshStructEscapedViaAssertNotNull".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1045)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1045), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1045), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_escaped_via_assert_not_null_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
    pub struct_type: *mut StructType,
    pub global: *mut WasmGlobal,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_ESCAPED_VIA_ASSERT_NOT_NULL_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(false),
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
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[
                        WASM_I32.to_value_type(),
                        WASM_I32.to_value_type(),
                        WASM_I32.to_value_type()
                    ]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(false),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        // Load elimination happens because `fresh` remains non-aliasing.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(CapturedOperation::is_empty(
                        TestInstance::get_capture(
                            test,
                            &rt::scoped(string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc",
                        ),
                        1155,
                        string::to_basic_string_view({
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_with_type_cast_and_annotation_test_test_info()
 {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetOnFreshStructWithTypeCastAndAnnotation".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1104)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1104), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1104), UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_on_fresh_struct_with_type_cast_and_annotation_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_ON_FRESH_STRUCT_WITH_TYPE_CAST_AND_ANNOTATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestVtable { destroy: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::destroy, delete: |p0| unsafe {
        WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) }, test_body: WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    pub base: WasmLoadEliminationReducerTest,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::setup_module(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::new(true),
        );
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation_test_body_closure(
                this as *mut ReducerTest,
                vector_of_initializer_list(initializer_list::of(&[
                    RegisterRepresentation::tagged(),
                    RegisterRepresentation::word_ptr()
                ])),
                &WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure { struct_type },
                (*this).base.module.get(),
                FunctionSig::build(
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[ValueType::ref_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::new(true),
                        RefTypeKind::Struct
                    )])
                )
            )
        );
        TestInstance::run_2::<
            AssemblerWasmLoadEliminationReducer,
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerWasmLoadEliminationReducer,
            List1GraphEmitter,
        >(test);
        let get1 = TestInstance::get_captured_as::<StructGetOp, { OperationT::<StructGetOp>::OPCODE as u8 }>(
            test,
            &rt::scoped(string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No load elimination for an intervening atomic Store.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &ptr::null_mut::<rt::c_void>(),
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

#[cfg(feature = "unittests")]
pub static WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_store_test_test_info() {
    *WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WasmStructGetInterveningAtomicStore".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1158)).0, get_type_id_wasm_load_elimination_reducer_test(), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1158), SuiteApiResolver::<WasmLoadEliminationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), 1158), UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest::release(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest>(TestFactoryImpl::<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest>::new_wasm_load_elimination_reducer_test_wasm_struct_get_intervening_atomic_store_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    pub struct_type: *mut StructType,
}

#[cfg(feature = "unittests")]
impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoadEliminationReducerTest::construct(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_LOAD_ELIMINATION_REDUCER_TEST_WASM_STRUCT_GET_INTERVENING_ATOMIC_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoadEliminationReducerTest::destroy(this as *mut WasmLoadEliminationReducerTest);
    }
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

#[cfg(feature = "unittests")]
rt::forward!(WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure as Call_2: call(this: *const Self, asm: *mut TestInstance) = Self::call);
