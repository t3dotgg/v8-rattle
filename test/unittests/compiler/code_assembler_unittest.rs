// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-assembler-unittest.cc

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::{kHeapObjectTag, kSmiShiftSize, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3e66_73e66, make_unique_T_712, unique_ptr_080c, unique_ptr_0faa, unique_ptr_1081, unique_ptr_1406,
    unique_ptr_3649, unique_ptr_4579, unique_ptr_6854, unique_ptr_6a9f, unique_ptr_6e4c, unique_ptr_805b,
    unique_ptr_849e, unique_ptr_b0ee, unique_ptr_be0d, unique_ptr_bf12, unique_ptr_c768, unique_ptr_db45,
    unique_ptr_dc4b, unique_ptr_dfb4, unique_ptr_e287, unique_ptr_e49e, unique_ptr_f512, unique_ptr_ff2b,
    unique_ptr_ff7d,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::logging::{
    CmpEQImpl_Node_ptr, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_4928f, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_Map, PhiMachineRepresentationOf_Smi,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Int32T, Int64T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_Object, TNode,
    WordT,
};
use crate::src::common::globals::{
    JSParameterCount, OLD_SPACE, branch_hint, convert_receiver_mode, garbage_collection_reason,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerVariable, CodeAssembler_CheckedNode, ScopedExceptionHandler,
    TypedCodeAssemblerVariable,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Boolean, True};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{JSAny, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_377ff, __Cr_source_location___impl_value_51f4c,
    __Cr_source_location___impl_value_623c4,
};
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_TNode_Int32T_ref_5266;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithInternalIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn SmiTag(m: *mut CodeAssembler, value: TNode<IntPtrT>) -> TNode<Smi> {
    let mut constant_value: i32 = 0;
    if CodeAssembler::TryToInt32Constant(m, TNode::<IntegralT>::new_T::<IntPtrT>(value), &raw mut constant_value)
        && Smi::IsValid_i32(constant_value)
    {
        return CodeAssembler::SmiConstant_Tagged_Smi(m, Smi::FromInt(constant_value));
    }
    CodeAssembler::BitcastWordToTaggedSigned(
        m,
        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordShl_TNode_IntPtrT(
            m,
            value,
            TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                m,
                (kSmiShiftSize + kSmiTagSize) as isize,
            )),
        )),
    )
}

pub unsafe fn UndefinedConstant(m: *mut CodeAssembler) -> *mut Node {
    CodeAssembler::LoadRoot(m, root_index::kUndefinedValue).to_Node_ptr()
}

pub unsafe fn LoadObjectField(m: *mut CodeAssembler, object: *mut Node, offset: i32, type_: MachineType) -> *mut Node {
    CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
        m,
        type_,
        object,
        CodeAssembler::IntPtrConstant(m, offset.wrapping_sub(kHeapObjectTag) as isize).to_Node_ptr(),
    )
}

pub unsafe fn LoadMap(m: *mut CodeAssembler, object: *mut Node) -> *mut Node {
    LoadObjectField(m, object, JSObject::kMapOffset, MachineType::AnyTagged())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleSmiReturn_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleSmiReturn_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleSmiReturn_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleSmiReturn_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleSmiReturn_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleSmiReturn_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleSmiReturn_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SimpleSmiReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleSmiReturn_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleSmiReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleSmiReturn_Test_vtable {
        destroy: CodeAssemblerTest_SimpleSmiReturn_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleSmiReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleSmiReturn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleSmiReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleSmiReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            TNode::<Object>::new_T::<Smi>(SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 37))),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            37,
            FunctionTester::CallChecked::<Smi>(ft).internal_op_deref_const_d0b72().value(),
        );
        rt::check!(_cmp, V8_Fatal, c"37 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_SimpleSmiReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleSmiReturn_Test_test_info_() {
    *CodeAssemblerTest_SimpleSmiReturn_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e287);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleSmiReturn".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        58,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    58,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    58,
                ),
                unique_ptr_e287::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleSmiReturn_Test>>(
                        TestFactoryImpl::<CodeAssemblerTest_SimpleSmiReturn_Test>::internal_new_d0403(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CodeAssemblerTest_SimpleSmiReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleIntPtrReturn_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleIntPtrReturn_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleIntPtrReturn_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleIntPtrReturn_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleIntPtrReturn_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleIntPtrReturn_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleIntPtrReturn_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SimpleIntPtrReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleIntPtrReturn_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleIntPtrReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleIntPtrReturn_Test_vtable {
        destroy: CodeAssemblerTest_SimpleIntPtrReturn_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleIntPtrReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleIntPtrReturn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleIntPtrReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleIntPtrReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut test: i32 = 0;
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            CodeAssembler::BitcastWordToTagged(
                &raw mut m,
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut m,
                    &raw mut test as usize as isize,
                )),
            ),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
        let _cmp = CmpEQImpl_usize_usize(
            &raw mut test as usize,
            result.ToHandleChecked().internal_op_deref_const_1a7e3().base.ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<Address>(&test) == (*result.ToHandleChecked()).ptr()");
    }
}

pub static CodeAssemblerTest_SimpleIntPtrReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleIntPtrReturn_Test_test_info_() {
    *CodeAssemblerTest_SimpleIntPtrReturn_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ff2b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleIntPtrReturn".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        67,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    67,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    67,
                ),
                unique_ptr_ff2b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleIntPtrReturn_Test>>(
                        TestFactoryImpl::<CodeAssemblerTest_SimpleIntPtrReturn_Test>::internal_new_2e20d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CodeAssemblerTest_SimpleIntPtrReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleDoubleReturn_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleDoubleReturn_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleDoubleReturn_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleDoubleReturn_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleDoubleReturn_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleDoubleReturn_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleDoubleReturn_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SimpleDoubleReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleDoubleReturn_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleDoubleReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleDoubleReturn_Test_vtable {
        destroy: CodeAssemblerTest_SimpleDoubleReturn_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleDoubleReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleDoubleReturn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleDoubleReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleDoubleReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeAssembler::NumberConstant(
                &raw mut m, 0.5,
            )),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        let _cmp = CmpEQImpl_f64_f64(
            0.5,
            HeapNumber::value(
                FunctionTester::CallChecked::<HeapNumber>(ft).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0.5 == ft.CallChecked<HeapNumber>()->value()");
    }
}

pub static CodeAssemblerTest_SimpleDoubleReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleDoubleReturn_Test_test_info_() {
    *CodeAssemblerTest_SimpleDoubleReturn_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1406);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleDoubleReturn".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        79,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    79,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    79,
                ),
                unique_ptr_1406::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleDoubleReturn_Test>>(
                        TestFactoryImpl::<CodeAssemblerTest_SimpleDoubleReturn_Test>::internal_new_76708(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CodeAssemblerTest_SimpleDoubleReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallRuntime1Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallRuntime1Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime1Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime1Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime1Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime1Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime1Arg_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime1Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleCallRuntime1Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleCallRuntime1Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleCallRuntime1Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleCallRuntime1Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleCallRuntime1Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleCallRuntime1Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleCallRuntime1Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallRuntime1Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole::<Context>(
            &raw mut m,
            Handle::<Context>::new_T_172::<NativeContext>(Isolate::native_context(isolate)),
        );
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 0));
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Smi, Object>(
                &raw mut m,
                Runtime::kIsSmi,
                TNode::<Object>::new_T::<Context>(context),
                b,
            ),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        rt::check!(
            FunctionTester::CallChecked::<Boolean>(ft).is_identical_to::<True>(
                FactoryBase::<Factory>::internal_true_value_175bd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
            ),
            V8_Fatal,
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CodeAssemblerTest_SimpleCallRuntime1Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallRuntime1Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallRuntime1Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be0d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallRuntime1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_be0d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleCallRuntime1Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleCallRuntime1Arg_Test>::internal_new_03c74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallRuntime1Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole::<Context>(
            &raw mut m,
            Handle::<Context>::new_T_172::<NativeContext>(Isolate::native_context(isolate)),
        );
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 0));
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_1417::<Smi>(
            &raw mut m,
            Runtime::kIsSmi,
            TNode::<Object>::new_T::<Context>(context),
            b,
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        rt::check!(
            FunctionTester::CallChecked::<Boolean>(ft).is_identical_to::<True>(
                FactoryBase::<Factory>::internal_true_value_175bd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
            ),
            V8_Fatal,
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc4b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleTailCallRuntime1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_dc4b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test>::internal_new_37f2c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallRuntime2Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallRuntime2Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime2Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime2Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime2Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime2Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime2Arg_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SimpleCallRuntime2Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleCallRuntime2Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleCallRuntime2Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleCallRuntime2Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleCallRuntime2Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleCallRuntime2Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleCallRuntime2Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleCallRuntime2Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallRuntime2Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole::<Context>(
            &raw mut m,
            Handle::<Context>::new_T_172::<NativeContext>(Isolate::native_context(isolate)),
        );
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 2));
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 4));
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<Smi, Smi, Object>(
                &raw mut m,
                Runtime::kAdd,
                TNode::<Object>::new_T::<Context>(context),
                a,
                b,
            ),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            6,
            FunctionTester::CallChecked::<Smi>(ft).internal_op_deref_const_d0b72().value(),
        );
        rt::check!(_cmp, V8_Fatal, c"6 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_SimpleCallRuntime2Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallRuntime2Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallRuntime2Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3649);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallRuntime2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_3649::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleCallRuntime2Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleCallRuntime2Arg_Test>::internal_new_f838c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallRuntime2Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole::<Context>(
            &raw mut m,
            Handle::<Context>::new_T_172::<NativeContext>(Isolate::native_context(isolate)),
        );
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 2));
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 4));
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<Smi, Smi>(
            &raw mut m,
            Runtime::kAdd,
            TNode::<Object>::new_T::<Context>(context),
            a,
            b,
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            0,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            6,
            FunctionTester::CallChecked::<Smi>(ft).internal_op_deref_const_d0b72().value(),
        );
        rt::check!(_cmp, V8_Fatal, c"6 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleTailCallRuntime2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_6a9f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test>::internal_new_06041(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn CreateSumAllArgumentsFunction(ft: *mut FunctionTester) -> Handle<JSFunction> {
    let source: *const i8 = c"(function() {\n  var sum = 0 + this;\n  for (var i = 0; i < arguments.length; i++) {\n    sum += arguments[i];\n  }\n  return sum;\n})".as_ptr();
    FunctionTester::NewFunction(ft, source)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction0Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction0Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction0Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction0Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction0Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction0Arg_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction0Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleCallJSFunction0Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleCallJSFunction0Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleCallJSFunction0Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleCallJSFunction0Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let kNumParams: i32 = 1;
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut m,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_623c4.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(&raw mut m);
        let receiver = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42));
        let result = TNode::<Object>::new_T::<JSAny>(CodeAssembler::CallJS(
            &raw mut m,
            Builtins::Call(convert_receiver_mode::kAny),
            context,
            TNode::<Object>::new_T::<JSFunction>(function),
            TNode::<JSAny>::new_T::<Smi>(receiver),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut m, result);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let sum = CreateSumAllArgumentsFunction(ft);
        let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::compiler_Call_T_43_024cf::<
            JSFunction,
        >(ft, sum));
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == *result.ToHandleChecked()");
    }
}

pub static CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db45);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallJSFunction0Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_db45::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleCallJSFunction0Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleCallJSFunction0Arg_Test>::internal_new_61606(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallJSFunction0Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction1Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction1Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction1Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction1Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction1Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction1Arg_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction1Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleCallJSFunction1Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleCallJSFunction1Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleCallJSFunction1Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleCallJSFunction1Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let kNumParams: i32 = 1;
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut m,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_377ff.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(&raw mut m);
        let receiver = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42));
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 13));
        let result = TNode::<Object>::new_T::<JSAny>(
            CodeAssembler::compiler_CallJS_Builtin_TNode_Context_TNode_Object_TNode_JSAny__cf195::<Smi>(
                &raw mut m,
                Builtins::Call(convert_receiver_mode::kAny),
                context,
                TNode::<Object>::new_T::<JSFunction>(function),
                TNode::<JSAny>::new_T::<Smi>(receiver),
                a,
            ),
        );
        CodeAssembler::Return_TNode_Object(&raw mut m, result);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let sum = CreateSumAllArgumentsFunction(ft);
        let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::compiler_Call_T_43_024cf::<
            JSFunction,
        >(ft, sum));
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(55),
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(55) == *result.ToHandleChecked()");
    }
}

pub static CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_805b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallJSFunction1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_805b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleCallJSFunction1Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleCallJSFunction1Arg_Test>::internal_new_b258a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallJSFunction1Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction2Arg_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction2Arg_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction2Arg_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction2Arg_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction2Arg_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction2Arg_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_SimpleCallJSFunction2Arg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_vtable {
        destroy: CodeAssemblerTest_SimpleCallJSFunction2Arg_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SimpleCallJSFunction2Arg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SimpleCallJSFunction2Arg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SimpleCallJSFunction2Arg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let kNumParams: i32 = 2;
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut m,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_51f4c.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(&raw mut m);
        let receiver = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42));
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 13));
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 153));
        let result = TNode::<Object>::new_T::<JSAny>(
            CodeAssembler::compiler_CallJS_Builtin_TNode_Context_TNode_Object_TNode_JSAny__a948f::<Smi>(
                &raw mut m,
                Builtins::Call(convert_receiver_mode::kAny),
                context,
                TNode::<Object>::new_T::<JSFunction>(function),
                TNode::<JSAny>::new_T::<Smi>(receiver),
                a,
                b,
            ),
        );
        CodeAssembler::Return_TNode_Object(&raw mut m, result);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let sum = CreateSumAllArgumentsFunction(ft);
        let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::compiler_Call_T_43_024cf::<
            JSFunction,
        >(ft, sum));
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(208),
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(208) == *result.ToHandleChecked()");
    }
}

pub static CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_080c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallJSFunction2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_080c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SimpleCallJSFunction2Arg_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SimpleCallJSFunction2Arg_Test>::internal_new_5c2f7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallJSFunction2Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge1_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge1_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_VariableMerge1_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_VariableMerge1_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_VariableMerge1_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_VariableMerge1_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_VariableMerge1_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_VariableMerge1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_VariableMerge1_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_VariableMerge1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_VariableMerge1_Test_vtable {
        destroy: CodeAssemblerTest_VariableMerge1_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_VariableMerge1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_VariableMerge1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_VariableMerge1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMerge1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(var1, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(var1, &raw mut m);
        let _var1 = rt::guard(var1);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(l2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(l2);
        rt::local!(merge, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(merge);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Int32Constant(&raw mut m, 1)),
            l1,
            l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, l2);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, merge);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
    }
}

pub static CodeAssemblerTest_VariableMerge1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMerge1_Test_test_info_() {
    *CodeAssemblerTest_VariableMerge1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMerge1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_bf12::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_VariableMerge1_Test>>(TestFactoryImpl::<
                        CodeAssemblerTest_VariableMerge1_Test,
                    >::internal_new_58b19(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMerge1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge2_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge2_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_VariableMerge2_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_VariableMerge2_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_VariableMerge2_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_VariableMerge2_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_VariableMerge2_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_VariableMerge2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_VariableMerge2_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_VariableMerge2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_VariableMerge2_Test_vtable {
        destroy: CodeAssemblerTest_VariableMerge2_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_VariableMerge2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_VariableMerge2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_VariableMerge2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMerge2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(var1, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(var1, &raw mut m);
        let _var1 = rt::guard(var1);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(l2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(l2);
        rt::local!(merge, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(merge);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Int32Constant(&raw mut m, 1)),
            l1,
            l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, l2);
        let temp2 = CodeAssembler::Int32Constant(&raw mut m, 2);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp2);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp2");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, merge);
        let _cmp = CmpNEImpl_TNode_Int32T_ref_5266(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() != temp");
    }
}

pub static CodeAssemblerTest_VariableMerge2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMerge2_Test_test_info_() {
    *CodeAssemblerTest_VariableMerge2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1081);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMerge2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_1081::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_VariableMerge2_Test>>(TestFactoryImpl::<
                        CodeAssemblerTest_VariableMerge2_Test,
                    >::internal_new_865f1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMerge2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge3_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge3_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_VariableMerge3_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_VariableMerge3_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_VariableMerge3_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_VariableMerge3_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_VariableMerge3_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_VariableMerge3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_VariableMerge3_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_VariableMerge3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_VariableMerge3_Test_vtable {
        destroy: CodeAssemblerTest_VariableMerge3_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_VariableMerge3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_VariableMerge3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_VariableMerge3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMerge3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(var1, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(var1, &raw mut m);
        let _var1 = rt::guard(var1);
        rt::local!(var2, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(var2, &raw mut m);
        let _var2 = rt::guard(var2);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(l2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(l2);
        rt::local!(merge, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(merge);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var2, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Int32Constant(&raw mut m, 1)),
            l1,
            l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, l2);
        let temp2 = CodeAssembler::Int32Constant(&raw mut m, 2);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp2);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp2");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, merge);
        let _cmp = CmpNEImpl_TNode_Int32T_ref_5266(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() != temp");
        let _cmp = CmpNEImpl_TNode_Int32T_ref_5266(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() != temp2");
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var2), temp);
        rt::check!(_cmp, V8_Fatal, c"var2.value() == temp");
    }
}

pub static CodeAssemblerTest_VariableMerge3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMerge3_Test_test_info_() {
    *CodeAssemblerTest_VariableMerge3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4579);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMerge3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                265,
            ),
            unique_ptr_4579::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_VariableMerge3_Test>>(TestFactoryImpl::<
                        CodeAssemblerTest_VariableMerge3_Test,
                    >::internal_new_bdf8b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMerge3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMergeBindFirst_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMergeBindFirst_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_VariableMergeBindFirst_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_VariableMergeBindFirst_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_VariableMergeBindFirst_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_VariableMergeBindFirst_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_VariableMergeBindFirst_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_VariableMergeBindFirst_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_VariableMergeBindFirst_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_VariableMergeBindFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_VariableMergeBindFirst_Test_vtable {
        destroy: CodeAssemblerTest_VariableMergeBindFirst_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_VariableMergeBindFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_VariableMergeBindFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_VariableMergeBindFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMergeBindFirst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(var1, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(var1, &raw mut m);
        let _var1 = rt::guard(var1);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(l2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(l2);
        rt::local!(merge, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            merge,
            &raw mut m,
            var1 as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _merge = rt::guard(merge);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Int32Constant(&raw mut m, 1)),
            l1,
            l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, merge);
        rt::check!(
            TypedCodeAssemblerVariable::<Int32T>::value(var1).to_Node_ptr() != temp.to_Node_ptr(),
            V8_Fatal,
            c"var1.value() != temp"
        );
        rt::check!(
            !TypedCodeAssemblerVariable::<Int32T>::value(var1).to_Node_ptr().is_null(),
            V8_Fatal,
            c"(var1.value()) != nullptr"
        );
        CodeAssembler::Goto(&raw mut m, end);
        CodeAssembler::Bind(&raw mut m, l2);
        let temp2 = CodeAssembler::Int32Constant(&raw mut m, 2);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(var1, temp2);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp2");
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, end);
        rt::check!(
            TypedCodeAssemblerVariable::<Int32T>::value(var1).to_Node_ptr() != temp.to_Node_ptr(),
            V8_Fatal,
            c"var1.value() != temp"
        );
        rt::check!(
            !TypedCodeAssemblerVariable::<Int32T>::value(var1).to_Node_ptr().is_null(),
            V8_Fatal,
            c"(var1.value()) != nullptr"
        );
    }
}

pub static CodeAssemblerTest_VariableMergeBindFirst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMergeBindFirst_Test_test_info_() {
    *CodeAssemblerTest_VariableMergeBindFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6854);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMergeBindFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_6854::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_VariableMergeBindFirst_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_VariableMergeBindFirst_Test>::internal_new_c8fec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMergeBindFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMergeSwitch_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMergeSwitch_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_VariableMergeSwitch_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_VariableMergeSwitch_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_VariableMergeSwitch_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_VariableMergeSwitch_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_VariableMergeSwitch_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_VariableMergeSwitch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_VariableMergeSwitch_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_VariableMergeSwitch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_VariableMergeSwitch_Test_vtable {
        destroy: CodeAssemblerTest_VariableMergeSwitch_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_VariableMergeSwitch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_VariableMergeSwitch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_VariableMergeSwitch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMergeSwitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(var1, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(var1, &raw mut m);
        let _var1 = rt::guard(var1);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(l2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(l2);
        rt::local!(default_label, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(default_label, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _default_label = rt::guard(default_label);
        let mut labels: [*mut CodeAssemblerLabel; 2] = [l1, l2];
        let mut values: [i32; 2] = [1, 2];
        let temp1 = CodeAssembler::SmiConstant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Smi>::op_assign(var1, temp1);
        CodeAssembler::Switch(
            &raw mut m,
            CodeAssembler::Int32Constant(&raw mut m, 2).to_Node_ptr(),
            default_label,
            &raw mut values as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            2,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Smi>(temp1, TypedCodeAssemblerVariable::<Smi>::value(var1));
        rt::check!(_cmp, V8_Fatal, c"temp1 == var1.value()");
        CodeAssembler::Return_TNode_Object(&raw mut m, TNode::<Object>::new_T::<Smi>(temp1));
        CodeAssembler::Bind(&raw mut m, l2);
        let _cmp = base_CmpEQImpl_T_T_424_4928f::<Smi>(temp1, TypedCodeAssemblerVariable::<Smi>::value(var1));
        rt::check!(_cmp, V8_Fatal, c"temp1 == var1.value()");
        let temp2 = CodeAssembler::SmiConstant(&raw mut m, 7);
        TypedCodeAssemblerVariable::<Smi>::op_assign(var1, temp2);
        CodeAssembler::Goto(&raw mut m, default_label);
        CodeAssembler::Bind(&raw mut m, default_label);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            IrOpcode::kPhi,
            Node::opcode(TypedCodeAssemblerVariable::<Smi>::value(var1).to_Node_ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kPhi == (*var1.value()).opcode()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Operator::ValueInputCount(Node::op(TypedCodeAssemblerVariable::<Smi>::value(var1).to_Node_ptr())),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == (*var1.value()).op()->ValueInputCount()");
        let _cmp = CmpEQImpl_Node_ptr::<Smi>(
            temp1,
            NodeProperties::GetValueInput(TypedCodeAssemblerVariable::<Smi>::value(var1).to_Node_ptr(), 0),
        );
        rt::check!(_cmp, V8_Fatal, c"temp1 == NodeProperties::GetValueInput(var1.value(), 0)");
        let _cmp = CmpEQImpl_Node_ptr::<Smi>(
            temp2,
            NodeProperties::GetValueInput(TypedCodeAssemblerVariable::<Smi>::value(var1).to_Node_ptr(), 1),
        );
        rt::check!(_cmp, V8_Fatal, c"temp2 == NodeProperties::GetValueInput(var1.value(), 1)");
        CodeAssembler::Return_TNode_Object(&raw mut m, TNode::<Object>::new_T::<Smi>(temp1));
    }
}

pub static CodeAssemblerTest_VariableMergeSwitch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMergeSwitch_Test_test_info_() {
    *CodeAssemblerTest_VariableMergeSwitch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0faa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMergeSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_0faa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_VariableMergeSwitch_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_VariableMergeSwitch_Test>::internal_new_f8c11(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMergeSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SplitEdgeBranchMerge_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SplitEdgeBranchMerge_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SplitEdgeBranchMerge_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SplitEdgeBranchMerge_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SplitEdgeBranchMerge_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SplitEdgeBranchMerge_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SplitEdgeBranchMerge_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SplitEdgeBranchMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SplitEdgeBranchMerge_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SplitEdgeBranchMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SplitEdgeBranchMerge_Test_vtable {
        destroy: CodeAssemblerTest_SplitEdgeBranchMerge_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SplitEdgeBranchMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SplitEdgeBranchMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SplitEdgeBranchMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SplitEdgeBranchMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(merge, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(merge);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Int32Constant(&raw mut m, 1)),
            l1,
            merge,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        CodeAssembler::Goto(&raw mut m, merge);
        CodeAssembler::Bind(&raw mut m, merge);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<Handle<Code>>(&mut CodeAssemblerTester::GenerateCode(asm_tester))];
    }
}

pub static CodeAssemblerTest_SplitEdgeBranchMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SplitEdgeBranchMerge_Test_test_info_() {
    *CodeAssemblerTest_SplitEdgeBranchMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfb4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitEdgeBranchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_dfb4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SplitEdgeBranchMerge_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SplitEdgeBranchMerge_Test>::internal_new_8e6d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SplitEdgeBranchMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SplitEdgeSwitchMerge_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SplitEdgeSwitchMerge_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_SplitEdgeSwitchMerge_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_SplitEdgeSwitchMerge_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_SplitEdgeSwitchMerge_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_SplitEdgeSwitchMerge_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_SplitEdgeSwitchMerge_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_SplitEdgeSwitchMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_SplitEdgeSwitchMerge_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_SplitEdgeSwitchMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_SplitEdgeSwitchMerge_Test_vtable {
        destroy: CodeAssemblerTest_SplitEdgeSwitchMerge_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_SplitEdgeSwitchMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_SplitEdgeSwitchMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_SplitEdgeSwitchMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SplitEdgeSwitchMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(l1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(l1);
        rt::local!(l2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(l2);
        rt::local!(l3, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(l3, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l3 = rt::guard(l3);
        rt::local!(default_label, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(default_label, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _default_label = rt::guard(default_label);
        let mut labels: [*mut CodeAssemblerLabel; 2] = [l1, l2];
        let mut values: [i32; 2] = [1, 2];
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Int32Constant(&raw mut m, 1)),
            l3,
            l1,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, l3);
        CodeAssembler::Switch(
            &raw mut m,
            CodeAssembler::Int32Constant(&raw mut m, 2).to_Node_ptr(),
            default_label,
            &raw mut values as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            2,
        );
        CodeAssembler::Bind(&raw mut m, l1);
        CodeAssembler::Goto(&raw mut m, l2);
        CodeAssembler::Bind(&raw mut m, l2);
        CodeAssembler::Goto(&raw mut m, default_label);
        CodeAssembler::Bind(&raw mut m, default_label);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<Handle<Code>>(&mut CodeAssemblerTester::GenerateCode(asm_tester))];
    }
}

pub static CodeAssemblerTest_SplitEdgeSwitchMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SplitEdgeSwitchMerge_Test_test_info_() {
    *CodeAssemblerTest_SplitEdgeSwitchMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f512);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitEdgeSwitchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_f512::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_SplitEdgeSwitchMerge_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_SplitEdgeSwitchMerge_Test>::internal_new_d4b7b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SplitEdgeSwitchMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestToConstant_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestToConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_TestToConstant_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_TestToConstant_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_TestToConstant_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_TestToConstant_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_TestToConstant_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_TestToConstant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_TestToConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_TestToConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_TestToConstant_Test_vtable {
        destroy: CodeAssemblerTest_TestToConstant_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_TestToConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_TestToConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_TestToConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_TestToConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut value32: i32 = 0;
        let mut value64: isize = 0;
        let a = CodeAssembler::Int32Constant(&raw mut m, 5);
        rt::check!(
            CodeAssembler::TryToInt32Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int32T>(a), &raw mut value32),
            V8_Fatal,
            c"m.TryToInt32Constant(a, &value32)"
        );
        rt::check!(
            CodeAssembler::TryToInt64Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int32T>(a), &raw mut value64),
            V8_Fatal,
            c"m.TryToInt64Constant(a, &value64)"
        );
        let mut b = CodeAssembler::Int64Constant(&raw mut m, 1 << 32);
        rt::check!(
            !CodeAssembler::TryToInt32Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int64T>(b), &raw mut value32),
            V8_Fatal,
            c"!m.TryToInt32Constant(b, &value32)"
        );
        rt::check!(
            CodeAssembler::TryToInt64Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int64T>(b), &raw mut value64),
            V8_Fatal,
            c"m.TryToInt64Constant(b, &value64)"
        );
        b = CodeAssembler::Int64Constant(&raw mut m, 13);
        rt::check!(
            CodeAssembler::TryToInt32Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int64T>(b), &raw mut value32),
            V8_Fatal,
            c"m.TryToInt32Constant(b, &value32)"
        );
        rt::check!(
            CodeAssembler::TryToInt64Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int64T>(b), &raw mut value64),
            V8_Fatal,
            c"m.TryToInt64Constant(b, &value64)"
        );
        let c = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut m,
            CodeAssembler::Int32Constant(&raw mut m, 13),
            CodeAssembler::Int32Constant(&raw mut m, 14),
        );
        rt::check!(
            !CodeAssembler::TryToInt32Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int32T>(c), &raw mut value32),
            V8_Fatal,
            c"!m.TryToInt32Constant(c, &value32)"
        );
        rt::check!(
            !CodeAssembler::TryToInt64Constant(&raw mut m, TNode::<IntegralT>::new_T::<Int32T>(c), &raw mut value64),
            V8_Fatal,
            c"!m.TryToInt64Constant(c, &value64)"
        );
        let d = CodeAssembler::ReinterpretCast::<IntPtrT>(&raw mut m, UndefinedConstant(&raw mut m));
        rt::check!(
            !CodeAssembler::TryToInt32Constant(&raw mut m, TNode::<IntegralT>::new_T::<IntPtrT>(d), &raw mut value32),
            V8_Fatal,
            c"!m.TryToInt32Constant(d, &value32)"
        );
        rt::check!(
            !CodeAssembler::TryToInt64Constant(&raw mut m, TNode::<IntegralT>::new_T::<IntPtrT>(d), &raw mut value64),
            V8_Fatal,
            c"!m.TryToInt64Constant(d, &value64)"
        );
    }
}

pub static CodeAssemblerTest_TestToConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_TestToConstant_Test_test_info_() {
    *CodeAssemblerTest_TestToConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestToConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                373,
            ),
            unique_ptr_b0ee::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_TestToConstant_Test>>(TestFactoryImpl::<
                        CodeAssemblerTest_TestToConstant_Test,
                    >::internal_new_65cd1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_TestToConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_DeferredCodePhiHints_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_DeferredCodePhiHints_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_DeferredCodePhiHints_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_DeferredCodePhiHints_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_DeferredCodePhiHints_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_DeferredCodePhiHints_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_DeferredCodePhiHints_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_DeferredCodePhiHints_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_DeferredCodePhiHints_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_DeferredCodePhiHints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_DeferredCodePhiHints_Test_vtable {
        destroy: CodeAssemblerTest_DeferredCodePhiHints_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_DeferredCodePhiHints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_DeferredCodePhiHints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_DeferredCodePhiHints_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_DeferredCodePhiHints_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(block1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(block1, &raw mut m, CodeAssemblerLabel::kDeferred);
        let _block1 = rt::guard(block1);
        CodeAssembler::Goto(&raw mut m, block1);
        CodeAssembler::Bind(&raw mut m, block1);
        {
            rt::local!(var_object, TypedCodeAssemblerVariable<Map>);
            TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(var_object, &raw mut m);
            let _var_object = rt::guard(var_object);
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                loop_,
                &raw mut m,
                var_object as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            TypedCodeAssemblerVariable::<Map>::op_assign(
                var_object,
                <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Map(&mut CodeAssembler::Cast(
                    &raw mut m,
                    LoadMap(&raw mut m, CodeAssembler::SmiConstant(&raw mut m, 0).to_Node_ptr()),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut m, loop_);
            CodeAssembler::Bind(&raw mut m, loop_);
            let map = <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Map(&mut CodeAssembler::Cast(
                &raw mut m,
                LoadMap(&raw mut m, TypedCodeAssemblerVariable::<Map>::value(var_object).to_Node_ptr()),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable::<Map>::op_assign(var_object, map);
            CodeAssembler::Goto(&raw mut m, loop_);
        }
        rt::check!(
            !CodeAssemblerTester::GenerateCode(asm_tester).base.is_null(),
            V8_Fatal,
            c"!asm_tester.GenerateCode().is_null()"
        );
    }
}

pub static CodeAssemblerTest_DeferredCodePhiHints_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_DeferredCodePhiHints_Test_test_info_() {
    *CodeAssemblerTest_DeferredCodePhiHints_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff7d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeferredCodePhiHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                400,
            ),
            unique_ptr_ff7d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_DeferredCodePhiHints_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_DeferredCodePhiHints_Test>::internal_new_a3b74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_DeferredCodePhiHints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestOutOfScopeVariable_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestOutOfScopeVariable_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_TestOutOfScopeVariable_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_TestOutOfScopeVariable_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_TestOutOfScopeVariable_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_TestOutOfScopeVariable_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_TestOutOfScopeVariable_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_TestOutOfScopeVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_TestOutOfScopeVariable_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_TestOutOfScopeVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_TestOutOfScopeVariable_Test_vtable {
        destroy: CodeAssemblerTest_TestOutOfScopeVariable_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_TestOutOfScopeVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_TestOutOfScopeVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_TestOutOfScopeVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_TestOutOfScopeVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(block1, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(block1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block1 = rt::guard(block1);
        rt::local!(block2, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(block2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block2 = rt::guard(block2);
        rt::local!(block3, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(block3, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block3 = rt::guard(block3);
        rt::local!(block4, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(block4, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block4 = rt::guard(block4);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                &raw mut m,
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                    &raw mut m,
                    CodeAssembler::UncheckedParameter::<Union_Smi_Object_aab6>(&raw mut m, 0),
                )),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(&raw mut m, 0)),
            )),
            block1,
            block4,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, block4);
        {
            rt::local!(var_object, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_object, &raw mut m,
            );
            let _var_object = rt::guard(var_object);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut m,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                    &raw mut m,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                        &raw mut m,
                        CodeAssembler::UncheckedParameter::<Union_Smi_Object_aab6>(&raw mut m, 0),
                    )),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(&raw mut m, 0)),
                )),
                block2,
                block3,
                branch_hint::kNone,
            );
            CodeAssembler::Bind(&raw mut m, block2);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_object, CodeAssembler::IntPtrConstant(&raw mut m, 55));
            CodeAssembler::Goto(&raw mut m, block1);
            CodeAssembler::Bind(&raw mut m, block3);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_object, CodeAssembler::IntPtrConstant(&raw mut m, 66));
            CodeAssembler::Goto(&raw mut m, block1);
        }
        CodeAssembler::Bind(&raw mut m, block1);
        rt::check!(
            !CodeAssemblerTester::GenerateCode(asm_tester).base.is_null(),
            V8_Fatal,
            c"!asm_tester.GenerateCode().is_null()"
        );
    }
}

pub static CodeAssemblerTest_TestOutOfScopeVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_TestOutOfScopeVariable_Test_test_info_() {
    *CodeAssemblerTest_TestOutOfScopeVariable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3e66_73e66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOutOfScopeVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                422,
            ),
            __Cr_unique_ptr_3e66_73e66::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_TestOutOfScopeVariable_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_TestOutOfScopeVariable_Test>::internal_new_cfe68(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_TestOutOfScopeVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_ExceptionHandler_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_ExceptionHandler_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_ExceptionHandler_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_ExceptionHandler_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_ExceptionHandler_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_ExceptionHandler_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_ExceptionHandler_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_ExceptionHandler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_ExceptionHandler_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_ExceptionHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_ExceptionHandler_Test_vtable {
        destroy: CodeAssemblerTest_ExceptionHandler_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_ExceptionHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_ExceptionHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_ExceptionHandler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_ExceptionHandler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let kNumParams: i32 = 0;
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        rt::local!(var, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut m, 0)),
            &raw mut m,
        );
        let _var = rt::guard(var);
        rt::local!(exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            exception,
            &raw mut m,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssemblerLabel::kDeferred,
        );
        let _exception = rt::guard(exception);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(handler, &raw mut m, exception, var);
            let _handler = rt::guard(handler);
            let context = CodeAssembler::HeapConstantNoHole::<Context>(
                &raw mut m,
                Handle::<Context>::new_T_172::<NativeContext>(Isolate::native_context(isolate)),
            );
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Smi, Object>(
                &raw mut m,
                Runtime::kThrow,
                TNode::<Object>::new_T::<Context>(context),
                CodeAssembler::SmiConstant(&raw mut m, 2),
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut m, 1)),
        );
        CodeAssembler::Bind(&raw mut m, exception);
        CodeAssembler::Return_TNode_Object(&raw mut m, TypedCodeAssemblerVariable::<Object>::value(var));
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            FunctionTester::CallChecked::<Smi>(ft).internal_op_deref_const_d0b72().value(),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_ExceptionHandler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_ExceptionHandler_Test_test_info_() {
    *CodeAssemblerTest_ExceptionHandler_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_849e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ExceptionHandler".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        454,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    454,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                    454,
                ),
                unique_ptr_849e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_ExceptionHandler_Test>>(
                        TestFactoryImpl::<CodeAssemblerTest_ExceptionHandler_Test>::internal_new_4de64(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CodeAssemblerTest_ExceptionHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestCodeAssemblerCodeComment_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_TestCodeAssemblerCodeComment_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_TestCodeAssemblerCodeComment_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_TestCodeAssemblerCodeComment_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_TestCodeAssemblerCodeComment_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_TestCodeAssemblerCodeComment_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_TestCodeAssemblerCodeComment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_vtable {
        destroy: CodeAssemblerTest_TestCodeAssemblerCodeComment_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_TestCodeAssemblerCodeComment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_TestCodeAssemblerCodeComment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_TestCodeAssemblerCodeComment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_test_info_() {
    *CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c768);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCodeAssemblerCodeComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                477,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                477,
            ),
            unique_ptr_c768::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_TestCodeAssemblerCodeComment_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_TestCodeAssemblerCodeComment_Test>::internal_new_6277c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_TestCodeAssemblerCodeComment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_StaticAssert_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_StaticAssert_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_StaticAssert_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_StaticAssert_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_StaticAssert_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_StaticAssert_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_StaticAssert_Test),
    pub Setup: unsafe fn(*mut CodeAssemblerTest_StaticAssert_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_StaticAssert_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_StaticAssert_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_StaticAssert_Test_vtable {
        destroy: CodeAssemblerTest_StaticAssert_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_StaticAssert_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_StaticAssert_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_StaticAssert_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_StaticAssert_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::StaticAssert(
            &raw mut m,
            CodeAssembler::ReinterpretCast::<BoolT>(
                &raw mut m,
                CodeAssembler::Int32Constant(&raw mut m, 1).to_Node_ptr(),
            ),
            c"unknown position".as_ptr(),
        );
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<Handle<Code>>(&mut CodeAssemblerTester::GenerateCode(asm_tester))];
    }
}

pub static CodeAssemblerTest_StaticAssert_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_StaticAssert_Test_test_info_() {
    *CodeAssemblerTest_StaticAssert_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e49e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StaticAssert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                503,
            ),
            unique_ptr_e49e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_StaticAssert_Test>>(TestFactoryImpl::<
                        CodeAssemblerTest_StaticAssert_Test,
                    >::internal_new_e2144(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_StaticAssert_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test),
    pub delete: unsafe fn(*mut CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test),
    pub SetUp: unsafe fn(*mut CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test),
    pub TearDown: unsafe fn(*mut CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test),
    pub TestBody: unsafe fn(*mut CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test),
    pub Setup:
        unsafe fn(*mut CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_vtable {
        destroy: CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _outer = rt::scoped(HandleScope::new(isolate));
        // This handle will keep alive the old optimized code below.
        let mut old_code: DirectHandle<Code>;
        {
            let mut inner = HandleScope::new(isolate);
            let _inner = rt::guard(&raw mut inner);
            let new_code: DirectHandle<Code> = {
                rt::local!(asm_tester, CodeAssemblerTester);
                CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(1), c"test".as_ptr());
                let _asm_tester = rt::guard(asm_tester);
                let mut m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester));
                let _m = rt::guard(&raw mut m);
                CodeAssembler::Return_TNode_Object(
                    &raw mut m,
                    TNode::<Object>::new_T::<Smi>(SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42))),
                );
                DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(
                    asm_tester,
                ))
            };
            let source: *const i8 = c"(function (a) {})".as_ptr();
            let function: Handle<JSFunction> = {
                rt::local!(t_1, FunctionTester);
                FunctionTester::ctor(t_1, isolate, source, 0);
                (*t_1).function
            };
            old_code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>(
                JSFunction::code(
                    function.internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            );
            JSFunction::UpdateCode(
                function.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                new_code.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            old_code = HandleScope::internal_CloseAndEscape_T_254_693d5::<Code>(&raw mut inner, old_code);
            // The function has been updated with new code. The entry in the dispatch
            // handle table now points to the new code. However, both the function and
            // the new code object are not reachable after this scope closes and will
            // be reclaimed by the GC. On the other hand, the old code escapes and
            // will not be reclaimed.
        }
        // The GC should correctly clear the stale dispatch table entry.
        Heap::CollectGarbage(
            Isolate::heap(isolate),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
    }
}

pub static CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_test_info_() {
    *CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e4c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearStaleDispatchHandleEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_6e4c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test>>(
                    TestFactoryImpl::<CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test>::internal_new_c77ce(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
