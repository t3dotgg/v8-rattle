// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc

use crate::include::v8_internal::kHeapObjectTag;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{VectorOf_OpIndex, VectorOf_V_Any};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{allocation_type, branch_hint, kTaggedAligned};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::builtin_call_descriptors::builtin_FindOrderedHashEntry_531_Arguments;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, OptionalV_Map, V_Any, V_HeapObject, V_Map,
    V_Object, V_Smi, V_String_, V_WasmTrustedInstanceData, V_Word32, V_Word64, V_bf85, v_traits_Word32,
    v_traits_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, LoadOp, LoadOp_Kind, OpEffects, Operation, ReturnOp, SelectOp, StructGetOp, TaggedBitcastOp,
    struct_set_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, memory_representation_enum,
};
use crate::src::compiler::wasm_compiler_definitions::{
    WasmTypeCheckConfig, kMayBeSubtype, kWithNullCheck, kWithoutNullCheck,
};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::copies::lib::initializer_list::{
    initializer_list_OpIndex, initializer_list_RegisterRepresentation, initializer_list_V_Any,
    initializer_list_ValueType,
};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::objects::string::ConsString;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::struct_types::{StructType, StructTypeBase_BuilderImpl_StructType_ValueType_Zone};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex, ValueType, kNoSuperType, kWasmI32, ref_type_kind};
use crate::src::wasm::wasm_module::{WasmGlobal, WasmModule};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmModule;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{
    ReducerTest, TestInstance, TestInstance_CaptureHelper, TestInstance_CapturedOperation,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_db65_712_4db65, __Cr_unique_ptr_a25e_6a25e, __Cr_unique_ptr_be39_bbe39,
    __Cr_unique_ptr_da76_bda76, make_unique_0297, make_unique_193e, make_unique_1e5f, make_unique_28fc,
    make_unique_4bf7, make_unique_4e38, make_unique_4ed6, make_unique_5934, make_unique_8546, make_unique_8d77,
    make_unique_8edc, make_unique_92e8, make_unique_95bf, make_unique_9db2, make_unique_aa60, make_unique_c226,
    make_unique_da39, make_unique_da49, make_unique_dbfb, make_unique_e106, make_unique_e4a5, make_unique_ee7a,
    make_unique_f569, make_unique_f8df, make_unique_ff0c, unique_ptr_07d0, unique_ptr_16be, unique_ptr_2f72,
    unique_ptr_39af, unique_ptr_3a5f, unique_ptr_404d, unique_ptr_46ba, unique_ptr_4c07, unique_ptr_4e95,
    unique_ptr_56f2, unique_ptr_5858, unique_ptr_6e25, unique_ptr_7479, unique_ptr_7df5, unique_ptr_7e9d,
    unique_ptr_8f43, unique_ptr_9be9, unique_ptr_b32e, unique_ptr_d836, unique_ptr_d83d, unique_ptr_e4f8,
    unique_ptr_ec2e, unique_ptr_edef,
};
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_V_Word32;
use crate::test_::unittests::copies::src::base::vector::{VectorOf_RegisterRepresentation, VectorOf_V_Word32};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerOpInterface_ad9f;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_const_ChangeOp_ptr_mutrtcvoid, CmpHelperNE_const_LoadOp_ptr_mutrtcvoid,
    CmpHelperNE_const_SelectOp_ptr_mutrtcvoid, CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid,
    CmpHelperNE_mutrtcvoid_const_ReturnOp_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_5e10, GetTypeId_LateLoadEliminationReducerTest, GetTypeId_WasmLoadEliminationReducerTest,
    SuiteApiResolver_LateLoadEliminationReducerTest, SuiteApiResolver_WasmLoadEliminationReducerTest,
    SuiteApiResolver_d96c,
};
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest {
    pub base: ReducerTest,
    pub flag_load_elimination_: FlagScope_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest),
    pub Setup: unsafe fn(*mut LateLoadEliminationReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_VTABLE: rt::Const<(rt::VTable<LateLoadEliminationReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LateLoadEliminationReducerTest_vtable {
            destroy: LateLoadEliminationReducerTest::dtor,
            delete: |p0| unsafe {
                LateLoadEliminationReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
        FlagScope_bool::dtor(&raw mut (*this).flag_load_elimination_);
        ReducerTest::dtor(this as *mut ReducerTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ReducerTest) = rt::zeroed!(ReducerTest);
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
        FlagScope_bool::ctor(
            &raw mut (*this).flag_load_elimination_,
            &raw mut (*v8_flags.p()).turboshaft_load_elimination,
            true,
        );
    }

    #[inline]
    pub unsafe fn StoreToObject(
        this: *mut Self,
        Asm: *mut TestInstance,
        object: V_HeapObject,
        offset: V_Word64,
        value: V_Any,
        memory_rep: MemoryRepresentation,
        write_barrier_kind: WriteBarrierKind,
        initializing_transitioning: bool,
    ) {
        AssemblerOpInterface_ad9f::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_e646c(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            object.base,
            OptionalOpIndex::new_OpIndex(offset.base),
            value.base,
            LoadOp_Kind::TaggedBase(),
            memory_rep,
            write_barrier_kind,
            kHeapObjectTag,
            initializing_transitioning as u8,
            false,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn LoadFromObject_Word32(
        this: *mut Self,
        Asm: *mut TestInstance,
        object: V_HeapObject,
        offset: V_Word64,
        memory_rep: MemoryRepresentation,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_9e018(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                object.base,
                OptionalOpIndex::new_OpIndex(offset.base),
                LoadOp_Kind::TaggedBase(),
                memory_rep,
                kHeapObjectTag,
                0,
            ),
        )
    }

    #[inline]
    pub unsafe fn CreateSimpleStoreLoadTest_Word32(
        ret: *mut TestInstance,
        this: *mut Self,
        mut store_rep: MemoryRepresentation,
        mut load_rep: MemoryRepresentation,
    ) {
        let mut t_1 = rt::room!([RegisterRepresentation; 2]);
        *(&raw mut t_1 as *mut RegisterRepresentation) = RegisterRepresentation::Tagged();
        *(&raw mut t_1 as *mut RegisterRepresentation).add(1) = v_traits_Word32::rep.base;
        let parameter_types = initializer_list_RegisterRepresentation {
            __begin_: &raw mut t_1 as *const RegisterRepresentation,
            __size_: 2,
        };
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__5224b(
            ret,
            this as *mut ReducerTest,
            VectorOf_RegisterRepresentation(parameter_types),
            &LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Word32_Lambda {
                this_: this,
                store_rep: &raw mut store_rep,
                load_rep: &raw mut load_rep,
            },
        );
    }

    #[inline]
    pub unsafe fn CreateSimpleStoreLoadTest_Word64(
        ret: *mut TestInstance,
        this: *mut Self,
        mut store_rep: MemoryRepresentation,
        mut load_rep: MemoryRepresentation,
    ) {
        let mut t_1 = rt::room!([RegisterRepresentation; 2]);
        *(&raw mut t_1 as *mut RegisterRepresentation) = RegisterRepresentation::Tagged();
        *(&raw mut t_1 as *mut RegisterRepresentation).add(1) = v_traits_Word64::rep.base;
        let parameter_types = initializer_list_RegisterRepresentation {
            __begin_: &raw mut t_1 as *const RegisterRepresentation,
            __size_: 2,
        };
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__0233f(
            ret,
            this as *mut ReducerTest,
            VectorOf_RegisterRepresentation(parameter_types),
            &LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Word64_Lambda {
                this_: this,
                store_rep: &raw mut store_rep,
                load_rep: &raw mut load_rep,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Word32_Lambda {
    pub this_: *mut LateLoadEliminationReducerTest,
    pub store_rep: *mut MemoryRepresentation,
    pub load_rep: *mut MemoryRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Word64_Lambda {
    pub this_: *mut LateLoadEliminationReducerTest,
    pub store_rep: *mut MemoryRepresentation,
    pub load_rep: *mut MemoryRepresentation,
}

impl LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Word32_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let object = V_HeapObject::Cast_Object(TestInstance::GetParameter_Object(Asm, 0));
        let offset = AssemblerOpInterface_ad9f::WordPtrConstant(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            5,
        );
        let value: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = TestInstance::GetParameter_Word32(Asm, 1).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        LateLoadEliminationReducerTest::StoreToObject(
            (*this).this_,
            Asm,
            object,
            offset,
            V_Any::new_Word32(value),
            *(*this).store_rep,
            kNoWriteBarrier,
            false,
        );
        let load: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = LateLoadEliminationReducerTest::LoadFromObject_Word32(
                (*this).this_,
                Asm,
                object,
                offset,
                *(*this).load_rep,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load.base,
        );
    }
}

impl LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Word64_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let object = V_HeapObject::Cast_Object(TestInstance::GetParameter_Object(Asm, 0));
        let offset = AssemblerOpInterface_ad9f::WordPtrConstant(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            5,
        );
        let value: V_Word64 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = TestInstance::GetParameter_Word64(Asm, 1).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word64::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        LateLoadEliminationReducerTest::StoreToObject(
            (*this).this_,
            Asm,
            object,
            offset,
            V_Any::new_Word64(value),
            *(*this).store_rep,
            kNoWriteBarrier,
            false,
        );
        let load: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = LateLoadEliminationReducerTest::LoadFromObject_Word32(
                (*this).this_,
                Asm,
                object,
                offset,
                *(*this).load_rep,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        LateLoadEliminationReducerTest::CreateSimpleStoreLoadTest_Word32(
            test,
            this as *mut LateLoadEliminationReducerTest,
            MemoryRepresentation::Int32(),
            MemoryRepresentation::Int32(),
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let ret_ = Operation::TryCast_ReturnOp(Graph::Get(
            TestInstance::graph(test),
            Graph::LastOperation(TestInstance::graph(test)),
        )) as *const ReturnOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_ReturnOp_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const ret_,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"ret->return_values().size()".as_ptr(),
                &1,
                &ReturnOp::return_values(ret_).size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let ret_val = *ReturnOp::return_values(ret_).op_index(0);
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_7, string);
                string::ctor_0(t_7.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::Is(
                        TestInstance::GetCapture(test, t_7.live()),
                        ret_val,
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        97,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"value\").Is(ret_val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_12, string);
                string::ctor_0(t_12.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_12.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        98,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_test_info_() {
    *LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f72);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Store_Int32_Load_Int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_2f72::release({
                *t_4.p() = make_unique_da39();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Store_Int32_Load_Int32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        LateLoadEliminationReducerTest::CreateSimpleStoreLoadTest_Word64(
            test,
            this as *mut LateLoadEliminationReducerTest,
            MemoryRepresentation::Int64(),
            MemoryRepresentation::Int64(),
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let ret_ = Operation::TryCast_ReturnOp(Graph::Get(
            TestInstance::graph(test),
            Graph::LastOperation(TestInstance::graph(test)),
        )) as *const ReturnOp;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_ReturnOp_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const ret_,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"ret->return_values().size()".as_ptr(),
                &1,
                &ReturnOp::return_values(ret_).size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let ret_val = *ReturnOp::return_values(ret_).op_index(0);
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_7, string);
                string::ctor_0(t_7.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::Is(
                        TestInstance::GetCapture(test, t_7.live()),
                        ret_val,
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        114,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"value\").Is(ret_val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_12, string);
                string::ctor_0(t_12.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_12.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        115,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_test_info_() {
    *LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d836);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Store_Int64_Load_Int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_d836::release({
                *t_4.p() = make_unique_e4a5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Store_Int64_Load_Int64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_5f092(
            test,
            this as *mut ReducerTest,
            2,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // Load should have been replaced by an int32 load.
        let load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::Int32()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::Int32(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Word32()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::Word32(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_11, string);
                string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_11.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        206,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        // The select uses the load as condition directly.
        let result: *const SelectOp = {
            rt::temp!(t_16, string);
            string::ctor_0(t_16.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_SelectOp(test, t_16.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_SelectOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const load,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_test_info_() {
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e95);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_Foldable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_4e95::release({
                *t_4.p() = make_unique_92e8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let result: V_Object = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::Conditional_Object_Object(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                TestInstance::GetParameter_Object(Asm, 0),
                TestInstance::GetParameter_Object(Asm, 1),
                branch_hint::kNone,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            result.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_e2a0b(
            test,
            this as *mut ReducerTest,
            1,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // Load should still be tagged.
        let load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::AnyTagged(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::Tagged(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_11, string);
                string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_11.live()),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        243,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_test_info_() {
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9be9);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_NonFoldable_AdditionalUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                222,
            ),
            unique_ptr_9be9::release({
                *t_4.p() = make_unique_f8df();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Conditional_Object_Object(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                TestInstance::GetParameter_Object(Asm, 0),
                load,
                branch_hint::kNone,
            )
            .base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_67dfc(
            test,
            this as *mut ReducerTest,
            1,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // Load should still be tagged.
        let load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        276,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::AnyTagged(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::Tagged(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_11, string);
                string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_11.live()),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        281,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        // The other load has been eliminated.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_16, string);
                string::ctor_0(t_16.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_16.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        285,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"other_load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        // The select's input is the first load.
        let result: *const SelectOp = {
            rt::temp!(t_21, string);
            string::ctor_0(t_21.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_SelectOp(test, t_21.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_SelectOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const load,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_test_info_() {
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d83d);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                255,
            ),
            unique_ptr_d83d::release({
                *t_4.p() = make_unique_28fc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let other_load: V_Object = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        let result: V_Object = {
            rt::temp!(t_12, string);
            rt::temp!(t_11, TestInstance_CaptureHelper);
            let a_10 = AssemblerOpInterface_ad9f::Conditional_Object_Object(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                TestInstance::GetParameter_Object(Asm, 0),
                other_load,
                branch_hint::kNone,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_11.p(), Asm, {
                string::ctor_0(t_12.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_12.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_11.live(), a_10))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            result.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_2e820(
            test,
            this as *mut ReducerTest,
            1,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // Load should have been replaced by an int32 load.
        let load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::Int32()".as_ptr(),
                &raw const (*load).loaded_rep,
                &MemoryRepresentation::Int32(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"load->result_rep".as_ptr(),
                c"RegisterRepresentation::Word32()".as_ptr(),
                &raw const (*load).result_rep,
                &RegisterRepresentation::Word32(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_11, string);
                string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_11.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        332,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_16, string);
                string::ctor_0(t_16.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_16.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        333,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"other_truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        // The other load should have been eliminated.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_21, string);
                string::ctor_0(t_21.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_21.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        337,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"other_load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        // The select uses the load as condition and the second input directly.
        let result: *const SelectOp = {
            rt::temp!(t_26, string);
            string::ctor_0(t_26.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_SelectOp(test, t_26.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_SelectOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const load,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const load,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_test_info_() {
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_39af);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_Foldable_ReplacingOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                304,
            ),
            unique_ptr_39af::release({
                *t_4.p() = make_unique_dbfb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let other_load: V_Object = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        let other_temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            other_load,
        );
        let other_truncate: V_Word32 = {
            rt::temp!(t_12, string);
            rt::temp!(t_11, TestInstance_CaptureHelper);
            let a_10 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(other_temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_11.p(), Asm, {
                string::ctor_0(t_12.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_12.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_11.live(), a_10))
        };
        let result: V_Word32 = {
            rt::temp!(t_15, string);
            rt::temp!(t_14, TestInstance_CaptureHelper);
            let a_13 = AssemblerOpInterface_ad9f::Conditional_Word32_Word32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                AssemblerOpInterface_ad9f::Word32Constant(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    42,
                ),
                other_truncate,
                branch_hint::kNone,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_14.p(), Asm, {
                string::ctor_0(t_15.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_15.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_14.live(), a_13))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::TagSmi(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(result),
            )
            .base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test),
    pub TearDown:
        unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test),
    pub TestBody:
        unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_3b6c6(
            test,
            this as *mut ReducerTest,
            1,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The other load should still be tagged.
        let other_load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"other_load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*other_load).loaded_rep,
                &MemoryRepresentation::AnyTagged(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"other_load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*other_load).result_rep,
                &RegisterRepresentation::Tagged(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        // The truncation chain should still be present.
        let truncate: *const ChangeOp = {
            rt::temp!(t_11, string);
            string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_ChangeOp(test, t_11.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_ChangeOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"truncate".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const truncate,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        // ... but the input is now the other load.
        let bitcast: *const TaggedBitcastOp = Operation::Cast_TaggedBitcastOp(Graph::Get(
            TestInstance::graph(test),
            ChangeOp::input_Untagged(truncate).base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_LoadOp_ptr_Operation_ptr(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"&test.graph().Get(bitcast.input())".as_ptr(),
                &raw const other_load,
                &Graph::Get(TestInstance::graph(test), TaggedBitcastOp::input(bitcast)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        // The load has been eliminated.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_18, string);
                string::ctor_0(t_18.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_18.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        // The select's input is unchanged.
        let result: *const SelectOp = {
            rt::temp!(t_23, string);
            string::ctor_0(t_23.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_SelectOp(test, t_23.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_SelectOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_ChangeOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"truncate".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const truncate,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"other_load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const other_load,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_test_info_()
{
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7479);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_7479::release({
                *t_4.p() = __Cr_make_unique_db65_712_4db65();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let other_load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let load: V_Object = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        let result: V_Object = {
            rt::temp!(t_12, string);
            rt::temp!(t_11, TestInstance_CaptureHelper);
            let a_10 = AssemblerOpInterface_ad9f::Conditional_Object_Object(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                TestInstance::GetParameter_Object(Asm, 0),
                other_load,
                branch_hint::kNone,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_11.p(), Asm, {
                string::ctor_0(t_12.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_12.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_11.live(), a_10))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            result.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_9bc8c(
            test,
            this as *mut ReducerTest,
            1,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The other load should be replaced by an int32 load.
        let other_load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"other_load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::Int32()".as_ptr(),
                &raw const (*other_load).loaded_rep,
                &MemoryRepresentation::Int32(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"other_load->result_rep".as_ptr(),
                c"RegisterRepresentation::Word32()".as_ptr(),
                &raw const (*other_load).result_rep,
                &RegisterRepresentation::Word32(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_11, string);
                string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_11.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        439,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_16, string);
                string::ctor_0(t_16.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_16.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        440,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"other_truncate\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        // The load has been eliminated.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_21, string);
                string::ctor_0(t_21.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_21.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        444,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        // The select uses the other load as condition and the second input directly.
        let result: *const SelectOp = {
            rt::temp!(t_26, string);
            string::ctor_0(t_26.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_SelectOp(test, t_26.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_SelectOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"other_load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const other_load,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_LoadOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->vfalse())".as_ptr(),
                c"other_load".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::vfalse(result).base),
                &raw const other_load,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_test_info_() {
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b32e);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_Foldable_ReplacedByOtherLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                410,
            ),
            unique_ptr_b32e::release({
                *t_4.p() = make_unique_1e5f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let other_load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"other_load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let load: V_Object = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        let other_temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            other_load,
        );
        let other_truncate: V_Word32 = {
            rt::temp!(t_12, string);
            rt::temp!(t_11, TestInstance_CaptureHelper);
            let a_10 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(other_temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_11.p(), Asm, {
                string::ctor_0(t_12.p(), c"other_truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_12.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_11.live(), a_10))
        };
        let result: V_Word32 = {
            rt::temp!(t_15, string);
            rt::temp!(t_14, TestInstance_CaptureHelper);
            let a_13 = AssemblerOpInterface_ad9f::Conditional_Word32_Word32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                AssemblerOpInterface_ad9f::Word32Constant(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    42,
                ),
                other_truncate,
                branch_hint::kNone,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_14.p(), Asm, {
                string::ctor_0(t_15.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_15.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_14.live(), a_13))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::TagSmi(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(result),
            )
            .base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_vtable {
    pub destroy:
        unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test),
    pub TearDown:
        unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test),
    pub TestBody:
        unsafe fn(*mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_VTABLE: rt::Const<
    (rt::VTable<LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_vtable {
        destroy: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_70943(
            test,
            this as *mut ReducerTest,
            1,
            &LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The load should still be tagged.
        let other_load: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"other_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const other_load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"other_load->loaded_rep".as_ptr(),
                c"MemoryRepresentation::AnyTagged()".as_ptr(),
                &raw const (*other_load).loaded_rep,
                &MemoryRepresentation::AnyTagged(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        482,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_00a6(
                &raw mut gtest_ar,
                c"other_load->result_rep".as_ptr(),
                c"RegisterRepresentation::Tagged()".as_ptr(),
                &raw const (*other_load).result_rep,
                &RegisterRepresentation::Tagged(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        // The truncation chain should still be present.
        let truncate: *const ChangeOp = {
            rt::temp!(t_11, string);
            string::ctor_0(t_11.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_ChangeOp(test, t_11.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_ChangeOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"truncate".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const truncate,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        487,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        // The select's input is unchanged.
        let result: *const SelectOp = {
            rt::temp!(t_15, string);
            string::ctor_0(t_15.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_SelectOp(test, t_15.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_SelectOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Operation_ptr_const_ChangeOp_ptr(
                &raw mut gtest_ar,
                c"&test.graph().Get(result->cond())".as_ptr(),
                c"truncate".as_ptr(),
                &Graph::Get(TestInstance::graph(test), SelectOp::cond(result).base),
                &raw const truncate,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_test_info_()
{
    *LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56f2);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                463,
            ),
            unique_ptr_56f2::release({
                *t_4.p() = make_unique_aa60();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let load: V_Object = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object(Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                RegisterRepresentation::Tagged(),
                0,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Object::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let temp = AssemblerOpInterface_ad9f::BitcastTaggedToWordPtrForTagAndSmiBits(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            load,
        );
        let truncate: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::TruncateWordPtrToWord32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(temp),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let result: V_Word64 = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::Conditional_Word64_Word64(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(truncate),
                AssemblerOpInterface_ad9f::BitcastTaggedToWordPtr(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    TestInstance::GetParameter_Object(Asm, 0),
                ),
                temp,
                branch_hint::kNone,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Word64::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::BitcastWordPtrToSmi(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                result,
            )
            .base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test),
    pub TearDown: unsafe fn(*mut LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test),
    pub TestBody: unsafe fn(*mut LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_vtable {
        destroy: LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__06862(
            test,
            this as *mut ReducerTest,
            VectorOf_RegisterRepresentation(initializer_list_RegisterRepresentation {
                __begin_: &[
                    RegisterRepresentation::Tagged(),
                    RegisterRepresentation::Tagged(),
                    RegisterRepresentation::WordPtr(),
                ] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation,
                __size_: 3,
            }),
            &LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // load1 MUST NOT be eliminated because obj1 may alias obj2 at runtime!
        let load1: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        531,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_test_info_() {
    *LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a25e_6a25e);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedStore_Invalidates_Offset_On_Other_Object".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                498,
            ),
            __Cr_unique_ptr_a25e_6a25e::release({
                *t_4.p() = make_unique_193e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let obj1 = V_HeapObject::Cast_Object(TestInstance::GetParameter_Object(Asm, 0));
        let obj2 = V_HeapObject::Cast_Object(TestInstance::GetParameter_Object(Asm, 1));
        let index = TestInstance::GetParameter_Word64(Asm, 2);
        // Initial load from obj2 at offset 8.
        let kOffset: i32 = 8;
        let kRep = MemoryRepresentation { value_: memory_representation_enum::kInt32 };
        let load0: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                obj2.base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                kRep,
                RegisterRepresentation::Word32(),
                kOffset,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load0".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_e646c(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            obj1.base,
            OptionalOpIndex::new_OpIndex(index.base),
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                42,
            )
            .base,
            LoadOp_Kind::TaggedBase(),
            kRep,
            kNoWriteBarrier,
            0,
            2,
            false,
            kTrustedPointerNullTag,
        );
        // Second load from obj2 at offset 8.
        let load1: V_Word32 = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                obj2.base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                kRep,
                RegisterRepresentation::Word32(),
                kOffset,
                0,
            );
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Word32(initializer_list_V_Word32 {
                __begin_: &[load0, load1] as *const [V_Word32; 2] as *const V_Word32,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test {
    pub base: LateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_vtable {
    pub destroy: unsafe fn(*mut LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test),
    pub delete: unsafe fn(*mut LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test),
    pub SetUp: unsafe fn(*mut LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test),
    pub TearDown:
        unsafe fn(*mut LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test),
    pub TestBody:
        unsafe fn(*mut LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test),
    pub Setup: unsafe fn(
        *mut LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_VTABLE: rt::Const<(
    rt::VTable<LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_vtable {
        destroy: LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test::dtor,
        delete: |p0| unsafe {
            LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::large!(effects_test, TestInstance);
            ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_142cc(effects_test, this as *mut ReducerTest, 2, &LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537 { _empty: 0 });
            let _effects_test = rt::guard(effects_test);
            let map_op: *const Operation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"map_op".as_ptr(), rt::zeroed!(allocator_i8));
                TestInstance_CapturedOperation::Get(TestInstance::GetCapture(effects_test, t_1.live()))
            };
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Operation::Effects(map_op).can_write()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_5, string);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor_string_view(t_4.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 548, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_5.p(), &raw const gtest_are_.assertion_result, c"map_op->Effects().can_write()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_5.live()
                        }));
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            {
                let t_7: OpEffects = Operation::Effects(map_op);
                let mut gtest_are_: AssertionResultExpectation = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(t_7.can_allocate()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(t_10.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 549, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"map_op->Effects().can_allocate".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }));
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            let set_op: *const Operation = {
                rt::temp!(t_12, string);
                string::ctor_0(t_12.p(), c"set_op".as_ptr(), rt::zeroed!(allocator_i8));
                TestInstance_CapturedOperation::Get(TestInstance::GetCapture(effects_test, t_12.live()))
            };
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Operation::Effects(set_op).can_write()),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(t_15.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 552, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_16.p(), &raw const gtest_are_.assertion_result, c"set_op->Effects().can_write()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_16.live()
                        }));
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let t_18: OpEffects = Operation::Effects(set_op);
                let mut gtest_are_: AssertionResultExpectation = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(t_18.can_allocate()),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, string);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(t_21.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 553, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_22.p(), &raw const gtest_are_.assertion_result, c"set_op->Effects().can_allocate".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_22.live()
                        }));
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            let int32_op: *const Operation = {
                rt::temp!(t_23, string);
                string::ctor_0(t_23.p(), c"int32_op".as_ptr(), rt::zeroed!(allocator_i8));
                TestInstance_CapturedOperation::Get(TestInstance::GetCapture(effects_test, t_23.live()))
            };
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Operation::Effects(int32_op).can_write()),
                    expected_result: false,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_27, string);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor_string_view(t_26.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 556, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_27.p(), &raw const gtest_are_.assertion_result, c"int32_op->Effects().can_write()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_27.live()
                        }));
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let t_29: OpEffects = Operation::Effects(int32_op);
                let mut gtest_are_: AssertionResultExpectation = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(t_29.can_allocate()),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_33, string);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor_string_view(t_32.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 557, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_33.p(), &raw const gtest_are_.assertion_result, c"int32_op->Effects().can_allocate".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_33.live()
                        }));
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
            {
                let mut t_35: OpEffects = Operation::Effects(int32_op);
                let o_34 = &raw mut t_35.produces;
                let mut gtest_are_: AssertionResultExpectation = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*o_34).load_heap_memory()),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_39, string);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor_string_view(t_38.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(), __size_: 82 }, 558, string::to_string_view({
                            GetBoolAssertionFailureMessage(t_39.p(), &raw const gtest_are_.assertion_result, c"int32_op->Effects().produces.load_heap_memory".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_39.live()
                        }));
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"AccessBuilder::ForConsStringFirst().offset".as_ptr(),
                c"AccessBuilder::ForThinStringActual().offset".as_ptr(),
                &AccessBuilder::ForConsStringFirst().offset,
                &AccessBuilder::ForThinStringActual().offset,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_f55ce(test, this as *mut ReducerTest, 3, &LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564 { _empty: 0 });
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The load from the escaped ConsString must NOT be replaced with `first0`.
        let escaped_load: *const LoadOp = {
            rt::temp!(t_43, string);
            string::ctor_0(t_43.p(), c"escaped_load".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_43.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"escaped_load".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const escaped_load,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
                return;
            }
        }
        // Non-escaping allocations remain eligible for load elimination.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_47, string);
                string::ctor_0(t_47.p(), c"local_load".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_47.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_51, string);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_50.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        605,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_51.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"local_load\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_51.live()
                        }),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
                return;
            }
        }
    }
}

pub static LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_test_info_()
{
    *LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_edef);
        string::ctor_0(t_1.p(), c"LateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindOrderedHashEntry_Invalidates_String_First_Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            GetTypeId_LateLoadEliminationReducerTest(),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver_LateLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                535,
            ),
            unique_ptr_edef::release({
                *t_4.p() = make_unique_9db2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537 {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let table = TestInstance::GetParameter_Object(Asm, 0);
        let key = V_Smi::Cast_Object(TestInstance::GetParameter_Object(Asm, 1));
        let map_op: V_Smi = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::FindOrderedHashMapEntry(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                table,
                key,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"map_op".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Smi::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let set_op: V_Smi = {
            rt::temp!(t_6, string);
            rt::temp!(t_5, TestInstance_CaptureHelper);
            let a_4 = AssemblerOpInterface_ad9f::FindOrderedHashSetEntry(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                table,
                key,
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_5.p(), Asm, {
                string::ctor_0(t_6.p(), c"set_op".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            });
            V_Smi::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_5.live(), a_4))
        };
        let int32_op: V_Word64 = {
            rt::temp!(t_9, string);
            rt::temp!(t_8, TestInstance_CaptureHelper);
            let a_7 = AssemblerOpInterface_ad9f::FindOrderedHashMapEntryForInt32Key(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                table,
                AssemblerOpInterface_ad9f::Word32Constant(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    0,
                ),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_8.p(), Asm, {
                string::ctor_0(t_9.p(), c"int32_op".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            });
            V_Word64::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_8.live(), a_7))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_OpIndex(initializer_list_OpIndex {
                __begin_: &[map_op.base, set_op.base, int32_op.base] as *const [OpIndex; 3] as *const OpIndex,
                __size_: 3,
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564 {
    pub _empty: u8,
}

impl LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let table = TestInstance::GetParameter_Object(Asm, 0);
        let first0 = V_String_::Cast_Object(TestInstance::GetParameter_Object(Asm, 1));
        let first1 = V_String_::Cast_Object(TestInstance::GetParameter_Object(Asm, 2));
        let mut escaped_alloc = AssemblerOpInterface_ad9f::Allocate_ConsString(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_ad9f::WordPtrConstant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                size_of::<ConsString>(),
            )),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        AssemblerOpInterface_ad9f::InitializeField_ConsString(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &raw mut escaped_alloc,
            &AccessBuilder::ForConsStringFirst(),
            V_Any::new_String_(first0),
        );
        let escaped_str = AssemblerOpInterface_ad9f::FinishInitialization_ConsString(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &raw mut escaped_alloc,
        );
        let mut local_alloc = AssemblerOpInterface_ad9f::Allocate_ConsString(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_ad9f::WordPtrConstant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                size_of::<ConsString>(),
            )),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        AssemblerOpInterface_ad9f::InitializeField_ConsString(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &raw mut local_alloc,
            &AccessBuilder::ForConsStringFirst(),
            V_Any::new_String_(first1),
        );
        let local_str = AssemblerOpInterface_ad9f::FinishInitialization_ConsString(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &raw mut local_alloc,
        );
        let entry = AssemblerOpInterface_ad9f::CallBuiltin_FindOrderedHashEntry_531(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            TestInstance::context(Asm),
            &builtin_FindOrderedHashEntry_531_Arguments { table, key: V_Object::new_ConsString(escaped_str) },
        );
        // String::MakeThin overwrites ConsString::first_ with ThinString::actual_.
        let escaped_load: V_String_ = {
            let mut t_4 = rt::room!(FieldAccess);
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::LoadField_String_(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                V_Object::new_ConsString(escaped_str),
                {
                    t_4 = AccessBuilder::ForThinStringActual();
                    &raw const t_4
                },
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"escaped_load".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_String_::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        let local_load: V_String_ = {
            let mut t_8 = rt::room!(FieldAccess);
            rt::temp!(t_7, string);
            rt::temp!(t_6, TestInstance_CaptureHelper);
            let a_5 = AssemblerOpInterface_ad9f::LoadField_String_(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                V_Object::new_ConsString(local_str),
                {
                    t_8 = AccessBuilder::ForConsStringFirst();
                    &raw const t_8
                },
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_6.p(), Asm, {
                string::ctor_0(t_7.p(), c"local_load".as_ptr(), rt::zeroed!(allocator_i8));
                t_7.live()
            });
            V_String_::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_6.live(), a_5))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_OpIndex(initializer_list_OpIndex {
                __begin_: &[entry.base, escaped_load.base, local_load.base] as *const [OpIndex; 3] as *const OpIndex,
                __size_: 3,
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest {
    pub base: LateLoadEliminationReducerTest,
    pub flag_wasm_shared_: FlagScope_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_vtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub SetUp: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub TearDown: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub TestBody: unsafe fn(*mut WasmLateLoadEliminationReducerTest),
    pub Setup: unsafe fn(*mut WasmLateLoadEliminationReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLateLoadEliminationReducerTest_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTest_vtable {
        destroy: WasmLateLoadEliminationReducerTest::dtor,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
        FlagScope_bool::dtor(&raw mut (*this).flag_wasm_shared_);
        LateLoadEliminationReducerTest::dtor(this as *mut LateLoadEliminationReducerTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducerTest::ctor(this as *mut LateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
        FlagScope_bool::ctor(&raw mut (*this).flag_wasm_shared_, &raw mut (*v8_flags.p()).wasm_shared, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test),
    pub SetUp: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test),
    pub TearDown: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test),
    pub TestBody: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test),
    pub Setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_vtable {
        destroy: WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test::dtor,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_2c188(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_1.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        644,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::ctor(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_test_info_() {
    *WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f43);
        string::ctor_0(t_1.p(), c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmTriviallyEliminatedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    622,
                );
                t_2.live()
            },
            GetTypeId_5e10(),
            SuiteApiResolver_d96c::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                622,
            ),
            SuiteApiResolver_d96c::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                622,
            ),
            unique_ptr_8f43::release({
                *t_4.p() = make_unique_e106();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::dtor(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let MakeLoad = WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm };
        let load0 = WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad);
        let load1: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Word32(initializer_list_V_Word32 {
                __begin_: &[load0, load1] as *const [V_Word32; 2] as *const V_Word32,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda_call_TestInstance_Lambda
{
    pub Asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V_Word32 {
        V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object((*this).Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Int32(),
                RegisterRepresentation::Word32(),
                4,
                0,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test),
    pub SetUp: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test),
    pub TearDown: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test),
    pub TestBody: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test),
    pub Setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_vtable {
        destroy: WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test::dtor,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_a905f(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let load1: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::ctor(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_test_info_() {
    *WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_da76_bda76);
        string::ctor_0(t_1.p(), c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmAtomicsNoElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    647,
                );
                t_2.live()
            },
            GetTypeId_5e10(),
            SuiteApiResolver_d96c::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                647,
            ),
            SuiteApiResolver_d96c::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                647,
            ),
            __Cr_unique_ptr_da76_bda76::release({
                *t_4.p() = make_unique_da49();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::dtor(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let MakeLoad =
            WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda_call_TestInstance_Lambda {
                Asm,
            };
        let load0 = WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad);
        let load1: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Word32(initializer_list_V_Word32 {
                __begin_: &[load0, load1] as *const [V_Word32; 2] as *const V_Word32,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V_Word32 {
        V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object((*this).Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase().Atomic(),
                MemoryRepresentation::Int32(),
                RegisterRepresentation::Word32(),
                4,
                0,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test),
    pub SetUp: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test),
    pub TearDown: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test),
    pub TestBody: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test),
    pub Setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_vtable {
        destroy: WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test::dtor,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_9aede(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_1.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        701,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"load1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::ctor(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_test_info_() {
    *WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07d0);
        string::ctor_0(t_1.p(), c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmInterveningNonAtomicStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    672,
                );
                t_2.live()
            },
            GetTypeId_5e10(),
            SuiteApiResolver_d96c::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                672,
            ),
            SuiteApiResolver_d96c::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                672,
            ),
            unique_ptr_07d0::release({
                *t_4.p() = make_unique_4e38();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::dtor(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let MakeLoad = WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm };
        let load0 = WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad);
        let fresh = AssemblerOpInterface_ad9f::FinishInitialization_HeapObject(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &mut AssemblerOpInterface_ad9f::Allocate_HeapObject(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_ad9f::WordPtrConstant(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    16,
                )),
                allocation_type::kSharedOld,
                kTaggedAligned,
            ),
        );
        AssemblerOpInterface_ad9f::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_e646c(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            fresh.base,
            OptionalOpIndex::new(),
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            )
            .base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::Int32(),
            kNoWriteBarrier,
            8,
            0,
            false,
            kTrustedPointerNullTag,
        );
        let load1: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Word32(initializer_list_V_Word32 {
                __begin_: &[load0, load1] as *const [V_Word32; 2] as *const V_Word32,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda
{
    pub Asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V_Word32 {
        V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object((*this).Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Int32(),
                RegisterRepresentation::Word32(),
                4,
                0,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test),
    pub SetUp: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test),
    pub TearDown: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test),
    pub TestBody: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test),
    pub Setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_vtable {
        destroy: WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test::dtor,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_5ea0b(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let load1: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::ctor(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_test_info_() {
    *WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_16be);
        string::ctor_0(t_1.p(), c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmInterveningAtomicStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            GetTypeId_5e10(),
            SuiteApiResolver_d96c::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver_d96c::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                704,
            ),
            unique_ptr_16be::release({
                *t_4.p() = make_unique_5934();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::dtor(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let MakeLoad = WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm };
        let load0 = WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad);
        let fresh = AssemblerOpInterface_ad9f::FinishInitialization_HeapObject(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &mut AssemblerOpInterface_ad9f::Allocate_HeapObject(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_ad9f::WordPtrConstant(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    16,
                )),
                allocation_type::kSharedOld,
                kTaggedAligned,
            ),
        );
        AssemblerOpInterface_ad9f::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_44f91(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            fresh.base,
            OptionalOpIndex::new(),
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            )
            .base,
            LoadOp_Kind::TaggedBase().Atomic(),
            MemoryRepresentation::Int32(),
            kNoWriteBarrier,
            optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
            8,
            0,
            false,
            kTrustedPointerNullTag,
        );
        let load1: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Word32(initializer_list_V_Word32 {
                __begin_: &[load0, load1] as *const [V_Word32; 2] as *const V_Word32,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V_Word32 {
        V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object((*this).Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Int32(),
                RegisterRepresentation::Word32(),
                4,
                0,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test {
    pub base: WasmLateLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test),
    pub delete: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test),
    pub SetUp: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test),
    pub TearDown: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test),
    pub TestBody: unsafe fn(*mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test),
    pub Setup: unsafe fn(
        *mut WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_vtable {
        destroy: WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test::dtor,
        delete: |p0| unsafe {
            WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_c07a5(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_LateLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let load1: *const LoadOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_LoadOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_LoadOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"load1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const load1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::ctor(this as *mut WasmLateLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_test_info_() {
    *WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec2e);
        string::ctor_0(t_1.p(), c"WasmLateLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmInterveningAtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    739,
                );
                t_2.live()
            },
            GetTypeId_5e10(),
            SuiteApiResolver_d96c::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                739,
            ),
            SuiteApiResolver_d96c::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                739,
            ),
            unique_ptr_ec2e::release({
                *t_4.p() = make_unique_95bf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLateLoadEliminationReducerTest::dtor(this as *mut WasmLateLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let MakeLoad = WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm };
        let load0 = WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad);
        let fresh = AssemblerOpInterface_ad9f::FinishInitialization_HeapObject(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            &mut AssemblerOpInterface_ad9f::Allocate_HeapObject(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_ad9f::WordPtrConstant(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    16,
                )),
                allocation_type::kSharedOld,
                kTaggedAligned,
            ),
        );
        let intervening = V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                fresh.base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase().Atomic(),
                MemoryRepresentation::Int32(),
                RegisterRepresentation::Word32(),
                8,
                0,
            ),
        );
        let load1: V_Word32 = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda_call_TestInstance_Lambda::call(&raw const MakeLoad).base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"load1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Word32::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Word32(initializer_list_V_Word32 {
                __begin_: &[load0, intervening, load1] as *const [V_Word32; 3] as *const V_Word32,
                __size_: 3,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
}

impl WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V_Word32 {
        V_Word32::new_OpIndex(
            AssemblerOpInterface_ad9f::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_dfa02(
                &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter_Object((*this).Asm, 0).base,
                OptionalOpIndex::new(),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Int32(),
                RegisterRepresentation::Word32(),
                4,
                0,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest {
    pub base: ReducerTest,
    pub flag_load_elimination_: FlagScope_bool,
    pub flag_wasm_shared_: FlagScope_bool,
    pub module_: unique_ptr_WasmModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest),
    pub Setup: unsafe fn(*mut WasmLoadEliminationReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoadEliminationReducerTest_vtable {
            destroy: WasmLoadEliminationReducerTest::dtor,
            delete: |p0| unsafe {
                WasmLoadEliminationReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_WasmModule::dtor(&raw mut (*this).module_);
        FlagScope_bool::dtor(&raw mut (*this).flag_wasm_shared_);
        FlagScope_bool::dtor(&raw mut (*this).flag_load_elimination_);
        ReducerTest::dtor(this as *mut ReducerTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ReducerTest) = rt::zeroed!(ReducerTest);
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
        FlagScope_bool::ctor(
            &raw mut (*this).flag_load_elimination_,
            &raw mut (*v8_flags.p()).turboshaft_wasm_load_elimination,
            true,
        );
        FlagScope_bool::ctor(&raw mut (*this).flag_wasm_shared_, &raw mut (*v8_flags.p()).wasm_shared, true);
        (*this).module_ = unique_ptr_WasmModule::new_default_delete_WasmModule_0();
    }

    #[inline]
    pub unsafe fn SetupModule(this: *mut Self, shared: SharedFlag) -> *mut StructType {
        let p_1 = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
        WasmModule::ctor(p_1);
        unique_ptr_WasmModule::reset(&raw mut (*this).module_, p_1);
        let mut type_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            2,
            false,
            shared,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut type_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut type_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let type_ = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::Build(
            &raw mut type_builder,
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::kComputeOffsets,
        );
        WasmModule::AddStructTypeForTesting((*this).module_.op_arrow(), type_, kNoSuperType, true, shared);
        type_
    }

    #[inline]
    pub unsafe fn MakeStructGet(
        Asm: *mut TestInstance,
        struct_type: *mut StructType,
        memory_order: optional_AtomicMemoryOrder,
    ) -> V_Any {
        AssemblerOpInterface_ad9f::StructGet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            true,
            kWithNullCheck,
            memory_order,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(true),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_4e005(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda { struct_type },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(true),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_1.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        828,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5858);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmTriviallyEliminatedStructGet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    809,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                809,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                809,
            ),
            unique_ptr_5858::release({
                *t_4.p() = make_unique_4bf7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let get0 =
            WasmLoadEliminationReducerTest::MakeStructGet(Asm, (*this).struct_type, optional_AtomicMemoryOrder::new());
        let get1: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLoadEliminationReducerTest::MakeStructGet(
                Asm,
                (*this).struct_type,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get0, get1] as *const [V_Any; 2] as *const V_Any,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(true),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_3fc82(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda { struct_type },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(true),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let get1: *const StructGetOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_StructGetOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4f8);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmAtomicStructGetNoElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    831,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                831,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                831,
            ),
            unique_ptr_e4f8::release({
                *t_4.p() = make_unique_0297();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::MakeStructGet(
            Asm,
            (*this).struct_type,
            optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
        );
        let get1: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLoadEliminationReducerTest::MakeStructGet(
                Asm,
                (*this).struct_type,
                optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get0, get1] as *const [V_Any; 2] as *const V_Any,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(true),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_45c02(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda {
                struct_type,
            },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(true),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let get1: *const StructGetOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_StructGetOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        887,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_404d);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetInterveningAtomicStructSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    858,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                858,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                858,
            ),
            unique_ptr_404d::release({
                *t_4.p() = make_unique_f569();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let get0 =
            WasmLoadEliminationReducerTest::MakeStructGet(Asm, (*this).struct_type, optional_AtomicMemoryOrder::new());
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithNullCheck,
            optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
            kNoWriteBarrier,
            struct_set_op_kind::kAssign,
        );
        let get1: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLoadEliminationReducerTest::MakeStructGet(
                Asm,
                (*this).struct_type,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get0, get1] as *const [V_Any; 2] as *const V_Any,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_vtable {
    pub destroy:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test),
    pub delete:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test),
    pub SetUp:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test),
    pub TearDown:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test),
    pub TestBody:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_VTABLE:
    rt::Const<(
        rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody:
            WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_ad68d(test, this as *mut ReducerTest, 1, &WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda { struct_type }, (*this).base.module_.get(), FunctionSig::Build_Zone(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone), initializer_list_ValueType { __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2] as *const ValueType, __size_: 2 }, initializer_list_ValueType { __begin_: &[ValueType::Ref_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::base_new_bool_ref_758fd(false), ref_type_kind::kStruct)] as *const [ValueType; 1] as *const ValueType, __size_: 1 }));
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_1.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        919,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_test_info_()
 {
    *WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46ba);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetOnNonSharedStructInterveningAtomicStructSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    891,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                891,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                891,
            ),
            unique_ptr_46ba::release({
                *t_4.p() = make_unique_ff0c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda
{
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let get0 =
            WasmLoadEliminationReducerTest::MakeStructGet(Asm, (*this).struct_type, optional_AtomicMemoryOrder::new());
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            1,
            kWithNullCheck,
            optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
            kNoWriteBarrier,
            struct_set_op_kind::kAssign,
        );
        let get1: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLoadEliminationReducerTest::MakeStructGet(
                Asm,
                (*this).struct_type,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get0, get1] as *const [V_Any; 2] as *const V_Any,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_16aea(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda {
                struct_type,
            },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(false),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_1.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        951,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get1\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e25);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetInterveningStructSetOnFreshStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    923,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                923,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                923,
            ),
            unique_ptr_6e25::release({
                *t_4.p() = make_unique_c226();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let get0 =
            WasmLoadEliminationReducerTest::MakeStructGet(Asm, (*this).struct_type, optional_AtomicMemoryOrder::new());
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kInitialize,
        );
        let get1: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLoadEliminationReducerTest::MakeStructGet(
                Asm,
                (*this).struct_type,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get0, get1] as *const [V_Any; 2] as *const V_Any,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
        WasmModule::ctor(p_1);
        unique_ptr_WasmModule::reset(&raw mut (*this).base.module_, p_1);
        let mut super_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            1,
            false,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut super_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let super_type = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::Build(
            &raw mut super_builder,
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::kComputeOffsets,
        );
        WasmModule::AddStructTypeForTesting(
            (*this).base.module_.op_arrow(),
            super_type,
            kNoSuperType,
            false,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let mut sub_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            1,
            false,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut sub_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let sub_type = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::Build(
            &raw mut sub_builder,
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::kComputeOffsets,
        );
        WasmModule::AddStructTypeForTesting(
            (*this).base.module_.op_arrow(),
            sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            true,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_b286a(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda {
                super_type,
                sub_type,
            },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 1 } },
                        SharedFlag::base_new_bool_ref_758fd(false),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The supertype StructSet must invalidate the subtype entry on `fresh`.
        let get: *const StructGetOp = {
            rt::temp!(t_2, string);
            string::ctor_0(t_2.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_StructGetOp(test, t_2.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1004,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_be39_bbe39);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetOnFreshStructAfterSupertypeStructSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                955,
            ),
            __Cr_unique_ptr_be39_bbe39::release({
                *t_4.p() = make_unique_8edc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda {
    pub super_type: *mut StructType,
    pub sub_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                10,
            )),
            (*this).sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kInitialize,
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                20,
            )),
            (*this).super_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kAssign,
        );
        let get: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::StructGet(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                V_bf85::new_WasmStruct(fresh),
                (*this).sub_type,
                ModuleTypeIndex { base: TypeIndex { index: 1 } },
                0,
                true,
                kWithoutNullCheck,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get] as *const [V_Any; 1] as *const V_Any,
                __size_: 1,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_vtable {
    pub destroy:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test),
    pub delete:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test),
    pub SetUp:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test),
    pub TearDown:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test),
    pub TestBody:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_VTABLE:
    rt::Const<(
        rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_a4611(test, this as *mut ReducerTest, 1, &WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda { struct_type }, (*this).base.module_.get(), FunctionSig::Build_Zone(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone), initializer_list_ValueType { __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType, __size_: 1 }, initializer_list_ValueType { __begin_: &[ValueType::Ref_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index: 0 } }, SharedFlag::base_new_bool_ref_758fd(false), ref_type_kind::kStruct)] as *const [ValueType; 1] as *const ValueType, __size_: 1 }));
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The atomic StructSet must invalidate the entry on `fresh`.
        let get: *const StructGetOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_StructGetOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1041,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) = &raw const WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_test_info_()
 {
    *WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c07);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1008,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1008,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1008,
            ),
            unique_ptr_4c07::release({
                *t_4.p() = make_unique_8546();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                10,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kInitialize,
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                20,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
            kNoWriteBarrier,
            struct_set_op_kind::kAssign,
        );
        let get: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::StructGet(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                V_bf85::new_WasmStruct(fresh),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                kWithoutNullCheck,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get] as *const [V_Any; 1] as *const V_Any,
                __size_: 1,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let mut global: WasmGlobal = {
            let mut v_1 = rt::room!(WasmGlobal);
            v_1.type_ = ValueType::RefNull_ModuleTypeIndex(
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                SharedFlag::base_new_bool_ref_758fd(false),
                ref_type_kind::kStruct,
            );
            v_1.mutability = true;
            v_1.init = ConstantExpression::new();
            *v_1.index_in_buffer() = 0;
            v_1.shared = SharedFlag::base_new_bool_ref_758fd(false);
            v_1.imported = false;
            v_1.exported = false;
            v_1.initializer_ends_with_struct_new = false;
            v_1
        };
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_e4b91(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda {
                struct_type,
                global: &raw mut global,
            },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(false),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // `fresh` escaped via `AssertNotNull`, `WasmTypeAnnotation`, and
        // `WasmTypeCast` into `GlobalSet`, so the `StructSet` must invalidate its
        // field.
        let get: *const StructGetOp = {
            rt::temp!(t_2, string);
            string::ctor_0(t_2.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_StructGetOp(test, t_2.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e9d);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetOnFreshStructEscapedViaAssertNotNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1045,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1045,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1045,
            ),
            unique_ptr_7e9d::release({
                *t_4.p() = make_unique_ee7a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
    pub global: *mut WasmGlobal,
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                10,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kInitialize,
        );
        let nullable_struct_ref = ValueType::RefNull_ModuleTypeIndex(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::base_new_bool_ref_758fd(false),
            ref_type_kind::kStruct,
        );
        let struct_ref = ValueType::Ref_ModuleTypeIndex(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::base_new_bool_ref_758fd(false),
            ref_type_kind::kStruct,
        );
        let non_null = AssemblerOpInterface_ad9f::AssertNotNull(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Object::new_WasmStruct(fresh),
            nullable_struct_ref,
            trap_id::kTrapNullDereference,
        );
        let annotated = AssemblerOpInterface_ad9f::AnnotateWasmType_Object(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            non_null,
            struct_ref,
        );
        let casted = AssemblerOpInterface_ad9f::WasmTypeCast(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            annotated,
            OptionalV_Map::new_Map(V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0))),
            WasmTypeCheckConfig { from: nullable_struct_ref, to: struct_ref, exactness: kMayBeSubtype },
        );
        AssemblerOpInterface_ad9f::GlobalSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_WasmTrustedInstanceData::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            V_Any::new_Object(casted),
            (*this).global,
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                20,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kAssign,
        );
        let get: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::StructGet(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                V_bf85::new_WasmStruct(fresh),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                kWithoutNullCheck,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get] as *const [V_Any; 1] as *const V_Any,
                __size_: 1,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_vtable {
    pub destroy:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test),
    pub TearDown:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test),
    pub TestBody:
        unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_VTABLE: rt::Const<
    (rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_0901f(
            test,
            this as *mut ReducerTest,
            1,
            &WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda {
                struct_type,
            },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType(), kWasmI32.to_ValueType()]
                        as *const [ValueType; 3] as *const ValueType,
                    __size_: 3,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(false),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(
                        TestInstance::GetCapture(test, t_1.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                        },
                        1155,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.GetCapture(\"get\").IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_test_info_()
{
    *WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7df5);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetOnFreshStructWithTypeCastAndAnnotation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1104,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1104,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1104,
            ),
            unique_ptr_7df5::release({
                *t_4.p() = make_unique_4ed6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let nullable_struct_ref = ValueType::RefNull_ModuleTypeIndex(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::base_new_bool_ref_758fd(false),
            ref_type_kind::kStruct,
        );
        let struct_ref = ValueType::Ref_ModuleTypeIndex(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::base_new_bool_ref_758fd(false),
            ref_type_kind::kStruct,
        );
        let fresh = AssemblerOpInterface_ad9f::WasmAllocateStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::new_WasmStruct(fresh),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                10,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithoutNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kInitialize,
        );
        let is_null = AssemblerOpInterface_ad9f::IsNull(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Object::new_WasmStruct(fresh),
            nullable_struct_ref,
        );
        let type_check = AssemblerOpInterface_ad9f::WasmTypeCheck(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_Object::new_WasmStruct(fresh),
            OptionalV_Map::new_Map(V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0))),
            WasmTypeCheckConfig { from: nullable_struct_ref, to: struct_ref, exactness: kMayBeSubtype },
        );
        let annotated = V_Object::new_WasmStruct(AssemblerOpInterface_ad9f::AnnotateWasmType_WasmStruct(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            fresh,
            struct_ref,
        ));
        let casted = AssemblerOpInterface_ad9f::WasmTypeCast(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            annotated,
            OptionalV_Map::new_Map(V_Map::Cast_Object(TestInstance::GetParameter_Object(Asm, 0))),
            WasmTypeCheckConfig { from: nullable_struct_ref, to: struct_ref, exactness: kMayBeSubtype },
        );
        AssemblerOpInterface_ad9f::StructSet(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V_bf85::Cast_Object(TestInstance::GetParameter_Object(Asm, 0)),
            V_Any::new_Word32(AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                20,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            kWithNullCheck,
            optional_AtomicMemoryOrder::new(),
            kNoWriteBarrier,
            struct_set_op_kind::kAssign,
        );
        let get: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = AssemblerOpInterface_ad9f::StructGet(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                V_bf85::Cast_Object(casted),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                kWithoutNullCheck,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[V_Any::new_Word32(is_null), V_Any::new_Word32(type_check), get] as *const [V_Any; 3]
                    as *const V_Any,
                __size_: 3,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test {
    pub base: WasmLoadEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test),
    pub delete: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test),
    pub SetUp: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test),
    pub TearDown: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test),
    pub TestBody: unsafe fn(*mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test),
    pub Setup: unsafe fn(
        *mut WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_vtable {
        destroy: WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test::dtor,
        delete: |p0| unsafe {
            WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let struct_type = WasmLoadEliminationReducerTest::SetupModule(
            this as *mut WasmLoadEliminationReducerTest,
            SharedFlag::base_new_bool_ref_758fd(true),
        );
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__289c3(
            test,
            this as *mut ReducerTest,
            VectorOf_RegisterRepresentation(initializer_list_RegisterRepresentation {
                __begin_: &[RegisterRepresentation::Tagged(), RegisterRepresentation::WordPtr()]
                    as *const [RegisterRepresentation; 2] as *const RegisterRepresentation,
                __size_: 2,
            }),
            &WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda { struct_type },
            (*this).base.module_.get(),
            FunctionSig::Build_Zone(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                initializer_list_ValueType {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
                initializer_list_ValueType {
                    __begin_: &[ValueType::Ref_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        SharedFlag::base_new_bool_ref_758fd(true),
                        ref_type_kind::kStruct,
                    )] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
            ),
        );
        let _test = rt::guard(test);
        TestInstance::Run_WasmLoadEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let get1: *const StructGetOp = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
            TestInstance::GetCapturedAs_StructGetOp(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_StructGetOp_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"get1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const get1,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                        1185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducerTest::ctor(this as *mut WasmLoadEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_test_info_() {
    *WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a5f);
        string::ctor_0(t_1.p(), c"WasmLoadEliminationReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructGetInterveningAtomicStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1158,
                );
                t_2.live()
            },
            GetTypeId_WasmLoadEliminationReducerTest(),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1158,
            ),
            SuiteApiResolver_WasmLoadEliminationReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".as_ptr(),
                1158,
            ),
            unique_ptr_3a5f::release({
                *t_4.p() = make_unique_8d77();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducerTest::dtor(this as *mut WasmLoadEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda {
    pub struct_type: *mut StructType,
}

impl WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let get0 =
            WasmLoadEliminationReducerTest::MakeStructGet(Asm, (*this).struct_type, optional_AtomicMemoryOrder::new());
        AssemblerOpInterface_ad9f::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_44f91(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            TestInstance::GetParameter_Word64(Asm, 1).base,
            OptionalOpIndex::new(),
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            )
            .base,
            LoadOp_Kind::RawAligned().Atomic(),
            MemoryRepresentation::Int32(),
            kNoWriteBarrier,
            optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst),
            8,
            0,
            false,
            kTrustedPointerNullTag,
        );
        let get1: V_Any = {
            rt::temp!(t_3, string);
            rt::temp!(t_2, TestInstance_CaptureHelper);
            let a_1 = WasmLoadEliminationReducerTest::MakeStructGet(
                Asm,
                (*this).struct_type,
                optional_AtomicMemoryOrder::new(),
            )
            .base;
            TestInstance::CaptureHelperForMacro(t_2.p(), Asm, {
                string::ctor_0(t_3.p(), c"get1".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
            V_Any::new_OpIndex(TestInstance_CaptureHelper::op_assign(t_2.live(), a_1))
        };
        AssemblerOpInterface_ad9f::Return_V_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::Word32Constant(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                0,
            ),
            VectorOf_V_Any(initializer_list_V_Any {
                __begin_: &[get0, get1] as *const [V_Any; 2] as *const V_Any,
                __size_: 2,
            })
            .to_Vector_const_OpIndex_OpIndex(),
        );
    }
}
