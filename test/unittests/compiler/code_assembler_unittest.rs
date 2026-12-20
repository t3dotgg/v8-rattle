// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-assembler-unittest.cc

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::{kHeapObjectTag, kSmiShiftSize, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::src::compiler::code_assembler::{
    TypedCodeAssemblerVariable_Int32T, TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_Map,
    TypedCodeAssemblerVariable_Smi,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_Object, TNode_Smi, TNode_WordT};
use crate::src::common::globals::{
    JSParameterCount, OLD_SPACE, branch_hint, convert_receiver_mode, garbage_collection_reason,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerVariable, CodeAssembler_CheckedNode_Object_0,
    ScopedExceptionHandler, TypedCodeAssemblerVariable_Object,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::logging::CmpEQImpl_Value_Value;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Code, HandleScope, Handle_Context, Handle_JSFunction, direct_handle_Code};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref, CmpEQImpl_f64_f64};
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_4f07_712_c4f07, __Cr_make_unique_54ef_712_d54ef, __Cr_make_unique_8d4f_712_98d4f,
    __Cr_make_unique_d4e2_712_5d4e2, __Cr_unique_ptr_3e66_73e66, make_unique_02c7, make_unique_0e08, make_unique_1b86,
    make_unique_4368, make_unique_67d2, make_unique_6eb8, make_unique_72a0, make_unique_7a51, make_unique_7e37,
    make_unique_9687, make_unique_aa76, make_unique_c50b, make_unique_d429, make_unique_da2e, make_unique_eb95,
    make_unique_f092, make_unique_f6bc, make_unique_f8cf, make_unique_ff3f, make_unique_ff78, unique_ptr_080c,
    unique_ptr_0faa, unique_ptr_1081, unique_ptr_1406, unique_ptr_3649, unique_ptr_4579, unique_ptr_6854,
    unique_ptr_6a9f, unique_ptr_6e4c, unique_ptr_805b, unique_ptr_849e, unique_ptr_b0ee, unique_ptr_be0d,
    unique_ptr_bf12, unique_ptr_c768, unique_ptr_db45, unique_ptr_dc4b, unique_ptr_dfb4, unique_ptr_e287,
    unique_ptr_e49e, unique_ptr_f512, unique_ptr_ff2b, unique_ptr_ff7d,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_377ff, __Cr_source_location___impl_value_51f4c,
    __Cr_source_location___impl_value_623c4,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_TNode_Int32T_ref_47b7, CmpEQImpl_TNode_Smi_ref_Node_ptr, CmpEQImpl_TNode_Smi_ref_TNode_Smi_ref,
    CmpNEImpl_TNode_Int32T_ref_5266,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContext, SuiteApiResolver_TestWithNativeContext,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn SmiTag(m: *mut CodeAssembler, value: TNode_IntPtrT) -> TNode_Smi {
    let mut constant_value: i32 = 0;
    if CodeAssembler::TryToInt32Constant(m, TNode_IntegralT::new_IntPtrT(value), &raw mut constant_value)
        && Smi::IsValid_i32(constant_value)
    {
        return CodeAssembler::SmiConstant_Tagged_Smi(m, Smi::FromInt(constant_value));
    }
    CodeAssembler::BitcastWordToTaggedSigned(
        m,
        TNode_WordT::new_IntPtrT(CodeAssembler::WordShl_TNode_IntPtrT(
            m,
            value,
            TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(m, (kSmiShiftSize + kSmiTagSize) as isize)),
        )),
    )
}

pub unsafe fn UndefinedConstant(m: *mut CodeAssembler) -> *mut Node {
    CodeAssembler::LoadRoot(m, root_index::kUndefinedValue).to_Node_ptr()
}

pub unsafe fn LoadObjectField(m: *mut CodeAssembler, object: *mut Node, offset: i32, type_: MachineType) -> *mut Node {
    CodeAssembler::Load_Node_ptr(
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
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleSmiReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            TNode_Object::new_Smi(SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 37))),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(37, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
        rt::check!(_cmp, V8_Fatal, c"37 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_SimpleSmiReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleSmiReturn_Test_test_info_() {
    *CodeAssemblerTest_SimpleSmiReturn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e287);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleSmiReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_e287::release({
                *t_4.p() = __Cr_make_unique_8d4f_712_98d4f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleSmiReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleIntPtrReturn_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleIntPtrReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut test: i32 = 0;
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            CodeAssembler::BitcastWordToTagged(
                &raw mut m,
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut m, &raw mut test as usize as isize)),
            ),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call(&raw mut ft));
        let _cmp = CmpEQImpl_usize_usize(&raw mut test as usize, result.ToHandleChecked().op_deref().base.ptr());
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<Address>(&test) == (*result.ToHandleChecked()).ptr()");
    }
}

pub static CodeAssemblerTest_SimpleIntPtrReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleIntPtrReturn_Test_test_info_() {
    *CodeAssemblerTest_SimpleIntPtrReturn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff2b);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleIntPtrReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_ff2b::release({
                *t_4.p() = make_unique_d429();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleIntPtrReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleDoubleReturn_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleDoubleReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            TNode_Object::new_Number(CodeAssembler::NumberConstant(&raw mut m, 0.5)),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        let _cmp = CmpEQImpl_f64_f64(
            0.5,
            HeapNumber::value(FunctionTester::CallChecked_HeapNumber(&raw mut ft).op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"0.5 == ft.CallChecked<HeapNumber>()->value()");
    }
}

pub static CodeAssemblerTest_SimpleDoubleReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleDoubleReturn_Test_test_info_() {
    *CodeAssemblerTest_SimpleDoubleReturn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1406);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDoubleReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                79,
            ),
            unique_ptr_1406::release({
                *t_4.p() = make_unique_0e08();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleDoubleReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallRuntime1Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallRuntime1Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole_Context(
            &raw mut m,
            Handle_Context::new_NativeContext(Isolate::native_context(isolate)),
        );
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 0));
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            CodeAssembler::CallRuntime_Object_TNode_Smi(
                &raw mut m,
                Runtime::kIsSmi,
                TNode_Object::new_Context(context),
                b,
            ),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        rt::check!(
            FunctionTester::CallChecked_Boolean(&raw mut ft).is_identical_to_True(FactoryBase_Factory::true_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            V8_Fatal,
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CodeAssemblerTest_SimpleCallRuntime1Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallRuntime1Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallRuntime1Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be0d);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallRuntime1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_be0d::release({
                *t_4.p() = make_unique_67d2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallRuntime1Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole_Context(
            &raw mut m,
            Handle_Context::new_NativeContext(Isolate::native_context(isolate)),
        );
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 0));
        CodeAssembler::TailCallRuntime_TNode_Smi(&raw mut m, Runtime::kIsSmi, TNode_Object::new_Context(context), b);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        rt::check!(
            FunctionTester::CallChecked_Boolean(&raw mut ft).is_identical_to_True(FactoryBase_Factory::true_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            V8_Fatal,
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc4b);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleTailCallRuntime1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_dc4b::release({
                *t_4.p() = make_unique_c50b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleTailCallRuntime1Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallRuntime2Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallRuntime2Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole_Context(
            &raw mut m,
            Handle_Context::new_NativeContext(Isolate::native_context(isolate)),
        );
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 2));
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 4));
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            CodeAssembler::CallRuntime_Object_TNode_Smi_TNode_Smi(
                &raw mut m,
                Runtime::kAdd,
                TNode_Object::new_Context(context),
                a,
                b,
            ),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(6, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
        rt::check!(_cmp, V8_Fatal, c"6 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_SimpleCallRuntime2Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallRuntime2Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallRuntime2Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3649);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallRuntime2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_3649::release({
                *t_4.p() = make_unique_f6bc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallRuntime2Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::HeapConstantNoHole_Context(
            &raw mut m,
            Handle_Context::new_NativeContext(Isolate::native_context(isolate)),
        );
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 2));
        let b = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 4));
        CodeAssembler::TailCallRuntime_TNode_Smi_TNode_Smi(
            &raw mut m,
            Runtime::kAdd,
            TNode_Object::new_Context(context),
            a,
            b,
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(6, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
        rt::check!(_cmp, V8_Fatal, c"6 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a9f);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleTailCallRuntime2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_6a9f::release({
                *t_4.p() = make_unique_7e37();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleTailCallRuntime2Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

pub unsafe fn CreateSumAllArgumentsFunction(ft: *mut FunctionTester) -> Handle_JSFunction {
    let source: *const i8 = c"(function() {\n  var sum = 0 + this;\n  for (var i = 0; i < arguments.length; i++) {\n    sum += arguments[i];\n  }\n  return sum;\n})".as_ptr();
    FunctionTester::NewFunction(ft, source)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction0Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let kNumParams: i32 = 1;
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut m,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_623c4.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(&raw mut m);
        let receiver = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42));
        let result = TNode_Object::new_JSAny(CodeAssembler::CallJS(
            &raw mut m,
            Builtins::Call(convert_receiver_mode::kAny),
            context,
            TNode_Object::new_JSFunction(function),
            TNode_JSAny::new_Smi(receiver),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut m, result);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let sum = CreateSumAllArgumentsFunction(&raw mut ft);
        let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call_Handle_JSFunction(
            &raw mut ft,
            sum,
        ));
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(42), result.ToHandleChecked().op_deref());
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == *result.ToHandleChecked()");
    }
}

pub static CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallJSFunction0Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db45);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallJSFunction0Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_db45::release({
                *t_4.p() = __Cr_make_unique_4f07_712_c4f07();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallJSFunction0Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction1Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let kNumParams: i32 = 1;
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut m,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_377ff.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(&raw mut m);
        let receiver = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42));
        let a = SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 13));
        let result = TNode_Object::new_JSAny(CodeAssembler::CallJS_TNode_Smi(
            &raw mut m,
            Builtins::Call(convert_receiver_mode::kAny),
            context,
            TNode_Object::new_JSFunction(function),
            TNode_JSAny::new_Smi(receiver),
            a,
        ));
        CodeAssembler::Return_TNode_Object(&raw mut m, result);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let sum = CreateSumAllArgumentsFunction(&raw mut ft);
        let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call_Handle_JSFunction(
            &raw mut ft,
            sum,
        ));
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(55), result.ToHandleChecked().op_deref());
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(55) == *result.ToHandleChecked()");
    }
}

pub static CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallJSFunction1Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_805b);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallJSFunction1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_805b::release({
                *t_4.p() = make_unique_6eb8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallJSFunction1Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SimpleCallJSFunction2Arg_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let kNumParams: i32 = 2;
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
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
        let result = TNode_Object::new_JSAny(CodeAssembler::CallJS_TNode_Smi_TNode_Smi(
            &raw mut m,
            Builtins::Call(convert_receiver_mode::kAny),
            context,
            TNode_Object::new_JSFunction(function),
            TNode_JSAny::new_Smi(receiver),
            a,
            b,
        ));
        CodeAssembler::Return_TNode_Object(&raw mut m, result);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let sum = CreateSumAllArgumentsFunction(&raw mut ft);
        let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call_Handle_JSFunction(
            &raw mut ft,
            sum,
        ));
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(208), result.ToHandleChecked().op_deref());
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(208) == *result.ToHandleChecked()");
    }
}

pub static CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_test_info_() {
    *CodeAssemblerTest_SimpleCallJSFunction2Arg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_080c);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCallJSFunction2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_080c::release({
                *t_4.p() = make_unique_aa76();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SimpleCallJSFunction2Arg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge1_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMerge1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut var1 = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var1, &raw mut m);
        let _var1 = rt::guard(&raw mut var1);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut l2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(&raw mut l2);
        let mut merge = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(&raw mut merge);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_Int32T(CodeAssembler::Int32Constant(&raw mut m, 1)),
            &raw mut l1,
            &raw mut l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut l2);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut merge);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
    }
}

pub static CodeAssemblerTest_VariableMerge1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMerge1_Test_test_info_() {
    *CodeAssemblerTest_VariableMerge1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf12);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMerge1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_bf12::release({
                *t_4.p() = __Cr_make_unique_54ef_712_d54ef();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMerge1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge2_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMerge2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut var1 = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var1, &raw mut m);
        let _var1 = rt::guard(&raw mut var1);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut l2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(&raw mut l2);
        let mut merge = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(&raw mut merge);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_Int32T(CodeAssembler::Int32Constant(&raw mut m, 1)),
            &raw mut l1,
            &raw mut l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut l2);
        let temp2 = CodeAssembler::Int32Constant(&raw mut m, 2);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp2);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp2");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut merge);
        let _cmp = CmpNEImpl_TNode_Int32T_ref_5266(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() != temp");
    }
}

pub static CodeAssemblerTest_VariableMerge2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMerge2_Test_test_info_() {
    *CodeAssemblerTest_VariableMerge2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1081);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMerge2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_1081::release({
                *t_4.p() = make_unique_72a0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMerge2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMerge3_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMerge3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut var1 = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var1, &raw mut m);
        let _var1 = rt::guard(&raw mut var1);
        let mut var2 = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var2, &raw mut m);
        let _var2 = rt::guard(&raw mut var2);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut l2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(&raw mut l2);
        let mut merge = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(&raw mut merge);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var2, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_Int32T(CodeAssembler::Int32Constant(&raw mut m, 1)),
            &raw mut l1,
            &raw mut l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut l2);
        let temp2 = CodeAssembler::Int32Constant(&raw mut m, 2);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp2);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp2");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut merge);
        let _cmp = CmpNEImpl_TNode_Int32T_ref_5266(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() != temp");
        let _cmp = CmpNEImpl_TNode_Int32T_ref_5266(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() != temp2");
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var2), temp);
        rt::check!(_cmp, V8_Fatal, c"var2.value() == temp");
    }
}

pub static CodeAssemblerTest_VariableMerge3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMerge3_Test_test_info_() {
    *CodeAssemblerTest_VariableMerge3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4579);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMerge3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                265,
            ),
            unique_ptr_4579::release({
                *t_4.p() = __Cr_make_unique_d4e2_712_5d4e2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMerge3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMergeBindFirst_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMergeBindFirst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut var1 = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var1, &raw mut m);
        let _var1 = rt::guard(&raw mut var1);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut l2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(&raw mut l2);
        let mut merge = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut merge,
            &raw mut m,
            &raw mut var1 as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _merge = rt::guard(&raw mut merge);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        let temp = CodeAssembler::Int32Constant(&raw mut m, 0);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_Int32T(CodeAssembler::Int32Constant(&raw mut m, 1)),
            &raw mut l1,
            &raw mut l2,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut merge);
        rt::check!(
            TypedCodeAssemblerVariable_Int32T::value(&raw const var1).to_Node_ptr() != temp.to_Node_ptr(),
            V8_Fatal,
            c"var1.value() != temp"
        );
        rt::check!(
            !TypedCodeAssemblerVariable_Int32T::value(&raw const var1).to_Node_ptr().is_null(),
            V8_Fatal,
            c"(var1.value()) != nullptr"
        );
        CodeAssembler::Goto(&raw mut m, &raw mut end);
        CodeAssembler::Bind(&raw mut m, &raw mut l2);
        let temp2 = CodeAssembler::Int32Constant(&raw mut m, 2);
        TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var1, temp2);
        let _cmp = CmpEQImpl_TNode_Int32T_ref_47b7(TypedCodeAssemblerVariable_Int32T::value(&raw const var1), temp2);
        rt::check!(_cmp, V8_Fatal, c"var1.value() == temp2");
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut end);
        rt::check!(
            TypedCodeAssemblerVariable_Int32T::value(&raw const var1).to_Node_ptr() != temp.to_Node_ptr(),
            V8_Fatal,
            c"var1.value() != temp"
        );
        rt::check!(
            !TypedCodeAssemblerVariable_Int32T::value(&raw const var1).to_Node_ptr().is_null(),
            V8_Fatal,
            c"(var1.value()) != nullptr"
        );
    }
}

pub static CodeAssemblerTest_VariableMergeBindFirst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMergeBindFirst_Test_test_info_() {
    *CodeAssemblerTest_VariableMergeBindFirst_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6854);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMergeBindFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_6854::release({
                *t_4.p() = make_unique_f8cf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMergeBindFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_VariableMergeSwitch_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_VariableMergeSwitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut var1 = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var1, &raw mut m);
        let _var1 = rt::guard(&raw mut var1);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut l2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(&raw mut l2);
        let mut default_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut default_label, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _default_label = rt::guard(&raw mut default_label);
        let mut labels: [*mut CodeAssemblerLabel; 2] = [&raw mut l1, &raw mut l2];
        let mut values: [i32; 2] = [1, 2];
        let temp1 = CodeAssembler::SmiConstant(&raw mut m, 0);
        TypedCodeAssemblerVariable_Smi::op_assign(&raw mut var1, temp1);
        CodeAssembler::Switch(
            &raw mut m,
            CodeAssembler::Int32Constant(&raw mut m, 2).to_Node_ptr(),
            &raw mut default_label,
            &raw mut values as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            2,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        let a_2 = TypedCodeAssemblerVariable_Smi::value(&raw const var1);
        let _cmp: bool = CmpEQImpl_TNode_Smi_ref_TNode_Smi_ref(temp1, a_2);
        rt::check!(_cmp, V8_Fatal, c"temp1 == var1.value()");
        CodeAssembler::Return_TNode_Object(&raw mut m, TNode_Object::new_Smi(temp1));
        CodeAssembler::Bind(&raw mut m, &raw mut l2);
        let a_4 = TypedCodeAssemblerVariable_Smi::value(&raw const var1);
        let _cmp: bool = CmpEQImpl_TNode_Smi_ref_TNode_Smi_ref(temp1, a_4);
        rt::check!(_cmp, V8_Fatal, c"temp1 == var1.value()");
        let temp2 = CodeAssembler::SmiConstant(&raw mut m, 7);
        TypedCodeAssemblerVariable_Smi::op_assign(&raw mut var1, temp2);
        CodeAssembler::Goto(&raw mut m, &raw mut default_label);
        CodeAssembler::Bind(&raw mut m, &raw mut default_label);
        let _cmp = CmpEQImpl_Value_Value(
            IrOpcode::kPhi,
            Node::opcode(TypedCodeAssemblerVariable_Smi::value(&raw const var1).to_Node_ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kPhi == (*var1.value()).opcode()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            Operator::ValueInputCount(Node::op(TypedCodeAssemblerVariable_Smi::value(&raw const var1).to_Node_ptr())),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == (*var1.value()).op()->ValueInputCount()");
        let a_6 =
            NodeProperties::GetValueInput(TypedCodeAssemblerVariable_Smi::value(&raw const var1).to_Node_ptr(), 0);
        let _cmp: bool = CmpEQImpl_TNode_Smi_ref_Node_ptr(temp1, a_6);
        rt::check!(_cmp, V8_Fatal, c"temp1 == NodeProperties::GetValueInput(var1.value(), 0)");
        let a_8 =
            NodeProperties::GetValueInput(TypedCodeAssemblerVariable_Smi::value(&raw const var1).to_Node_ptr(), 1);
        let _cmp: bool = CmpEQImpl_TNode_Smi_ref_Node_ptr(temp2, a_8);
        rt::check!(_cmp, V8_Fatal, c"temp2 == NodeProperties::GetValueInput(var1.value(), 1)");
        CodeAssembler::Return_TNode_Object(&raw mut m, TNode_Object::new_Smi(temp1));
    }
}

pub static CodeAssemblerTest_VariableMergeSwitch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_VariableMergeSwitch_Test_test_info_() {
    *CodeAssemblerTest_VariableMergeSwitch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0faa);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariableMergeSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_0faa::release({
                *t_4.p() = make_unique_ff3f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_VariableMergeSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SplitEdgeBranchMerge_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SplitEdgeBranchMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut merge = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut merge, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _merge = rt::guard(&raw mut merge);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_Int32T(CodeAssembler::Int32Constant(&raw mut m, 1)),
            &raw mut l1,
            &raw mut merge,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        CodeAssembler::Goto(&raw mut m, &raw mut merge);
        CodeAssembler::Bind(&raw mut m, &raw mut merge);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_Handle_Code(&mut CodeAssemblerTester::GenerateCode(&raw mut asm_tester))];
    }
}

pub static CodeAssemblerTest_SplitEdgeBranchMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SplitEdgeBranchMerge_Test_test_info_() {
    *CodeAssemblerTest_SplitEdgeBranchMerge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfb4);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitEdgeBranchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_dfb4::release({
                *t_4.p() = make_unique_f092();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SplitEdgeBranchMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_SplitEdgeSwitchMerge_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_SplitEdgeSwitchMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut l1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l1 = rt::guard(&raw mut l1);
        let mut l2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l2 = rt::guard(&raw mut l2);
        let mut l3 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut l3, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _l3 = rt::guard(&raw mut l3);
        let mut default_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut default_label, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _default_label = rt::guard(&raw mut default_label);
        let mut labels: [*mut CodeAssemblerLabel; 2] = [&raw mut l1, &raw mut l2];
        let mut values: [i32; 2] = [1, 2];
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_Int32T(CodeAssembler::Int32Constant(&raw mut m, 1)),
            &raw mut l3,
            &raw mut l1,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l3);
        CodeAssembler::Switch(
            &raw mut m,
            CodeAssembler::Int32Constant(&raw mut m, 2).to_Node_ptr(),
            &raw mut default_label,
            &raw mut values as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            2,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut l1);
        CodeAssembler::Goto(&raw mut m, &raw mut l2);
        CodeAssembler::Bind(&raw mut m, &raw mut l2);
        CodeAssembler::Goto(&raw mut m, &raw mut default_label);
        CodeAssembler::Bind(&raw mut m, &raw mut default_label);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_Handle_Code(&mut CodeAssemblerTester::GenerateCode(&raw mut asm_tester))];
    }
}

pub static CodeAssemblerTest_SplitEdgeSwitchMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_SplitEdgeSwitchMerge_Test_test_info_() {
    *CodeAssemblerTest_SplitEdgeSwitchMerge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f512);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitEdgeSwitchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_f512::release({
                *t_4.p() = make_unique_4368();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_SplitEdgeSwitchMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestToConstant_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_TestToConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut value32: i32 = 0;
        let mut value64: isize = 0;
        let a = CodeAssembler::Int32Constant(&raw mut m, 5);
        rt::check!(
            CodeAssembler::TryToInt32Constant(&raw mut m, TNode_IntegralT::new_Int32T(a), &raw mut value32),
            V8_Fatal,
            c"m.TryToInt32Constant(a, &value32)"
        );
        rt::check!(
            CodeAssembler::TryToInt64Constant(&raw mut m, TNode_IntegralT::new_Int32T(a), &raw mut value64),
            V8_Fatal,
            c"m.TryToInt64Constant(a, &value64)"
        );
        let mut b = CodeAssembler::Int64Constant(&raw mut m, 1 << 32);
        rt::check!(
            !CodeAssembler::TryToInt32Constant(&raw mut m, TNode_IntegralT::new_Int64T(b), &raw mut value32),
            V8_Fatal,
            c"!m.TryToInt32Constant(b, &value32)"
        );
        rt::check!(
            CodeAssembler::TryToInt64Constant(&raw mut m, TNode_IntegralT::new_Int64T(b), &raw mut value64),
            V8_Fatal,
            c"m.TryToInt64Constant(b, &value64)"
        );
        b = CodeAssembler::Int64Constant(&raw mut m, 13);
        rt::check!(
            CodeAssembler::TryToInt32Constant(&raw mut m, TNode_IntegralT::new_Int64T(b), &raw mut value32),
            V8_Fatal,
            c"m.TryToInt32Constant(b, &value32)"
        );
        rt::check!(
            CodeAssembler::TryToInt64Constant(&raw mut m, TNode_IntegralT::new_Int64T(b), &raw mut value64),
            V8_Fatal,
            c"m.TryToInt64Constant(b, &value64)"
        );
        let c = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut m,
            CodeAssembler::Int32Constant(&raw mut m, 13),
            CodeAssembler::Int32Constant(&raw mut m, 14),
        );
        rt::check!(
            !CodeAssembler::TryToInt32Constant(&raw mut m, TNode_IntegralT::new_Int32T(c), &raw mut value32),
            V8_Fatal,
            c"!m.TryToInt32Constant(c, &value32)"
        );
        rt::check!(
            !CodeAssembler::TryToInt64Constant(&raw mut m, TNode_IntegralT::new_Int32T(c), &raw mut value64),
            V8_Fatal,
            c"!m.TryToInt64Constant(c, &value64)"
        );
        let d = CodeAssembler::ReinterpretCast_IntPtrT(&raw mut m, UndefinedConstant(&raw mut m));
        rt::check!(
            !CodeAssembler::TryToInt32Constant(&raw mut m, TNode_IntegralT::new_IntPtrT(d), &raw mut value32),
            V8_Fatal,
            c"!m.TryToInt32Constant(d, &value32)"
        );
        rt::check!(
            !CodeAssembler::TryToInt64Constant(&raw mut m, TNode_IntegralT::new_IntPtrT(d), &raw mut value64),
            V8_Fatal,
            c"!m.TryToInt64Constant(d, &value64)"
        );
    }
}

pub static CodeAssemblerTest_TestToConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_TestToConstant_Test_test_info_() {
    *CodeAssemblerTest_TestToConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0ee);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestToConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                373,
            ),
            unique_ptr_b0ee::release({
                *t_4.p() = make_unique_eb95();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_TestToConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_DeferredCodePhiHints_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_DeferredCodePhiHints_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut block1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut block1, &raw mut m, CodeAssemblerLabel::kDeferred);
        let _block1 = rt::guard(&raw mut block1);
        CodeAssembler::Goto(&raw mut m, &raw mut block1);
        CodeAssembler::Bind(&raw mut m, &raw mut block1);
        {
            let mut var_object = rt::room!(TypedCodeAssemblerVariable_Map);
            TypedCodeAssemblerVariable_Map::ctor(&raw mut var_object, &raw mut m);
            let _var_object = rt::guard(&raw mut var_object);
            let mut loop_ = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut loop_,
                &raw mut m,
                &raw mut var_object as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(&raw mut loop_);
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut var_object,
                CodeAssembler_CheckedNode_Object_0::to_TNode_Map_Map(&mut CodeAssembler::Cast(
                    &raw mut m,
                    LoadMap(&raw mut m, CodeAssembler::SmiConstant(&raw mut m, 0).to_Node_ptr()),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut m, &raw mut loop_);
            CodeAssembler::Bind(&raw mut m, &raw mut loop_);
            let map = CodeAssembler_CheckedNode_Object_0::to_TNode_Map_Map(&mut CodeAssembler::Cast(
                &raw mut m,
                LoadMap(&raw mut m, TypedCodeAssemblerVariable_Map::value(&raw const var_object).to_Node_ptr()),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_object, map);
            CodeAssembler::Goto(&raw mut m, &raw mut loop_);
        }
        rt::check!(
            !CodeAssemblerTester::GenerateCode(&raw mut asm_tester).base.is_null(),
            V8_Fatal,
            c"!asm_tester.GenerateCode().is_null()"
        );
    }
}

pub static CodeAssemblerTest_DeferredCodePhiHints_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_DeferredCodePhiHints_Test_test_info_() {
    *CodeAssemblerTest_DeferredCodePhiHints_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff7d);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeferredCodePhiHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                400,
            ),
            unique_ptr_ff7d::release({
                *t_4.p() = make_unique_7a51();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_DeferredCodePhiHints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestOutOfScopeVariable_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_TestOutOfScopeVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut block1 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut block1, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block1 = rt::guard(&raw mut block1);
        let mut block2 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut block2, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block2 = rt::guard(&raw mut block2);
        let mut block3 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut block3, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block3 = rt::guard(&raw mut block3);
        let mut block4 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut block4, &raw mut m, CodeAssemblerLabel::kNonDeferred);
        let _block4 = rt::guard(&raw mut block4);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut m,
                TNode_WordT::new_IntPtrT(CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                    &raw mut m,
                    CodeAssembler::UncheckedParameter_f608(&raw mut m, 0),
                )),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut m, 0)),
            )),
            &raw mut block1,
            &raw mut block4,
            branch_hint::kNone,
        );
        CodeAssembler::Bind(&raw mut m, &raw mut block4);
        {
            let mut var_object = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_object, &raw mut m);
            let _var_object = rt::guard(&raw mut var_object);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut m,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut m,
                    TNode_WordT::new_IntPtrT(CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                        &raw mut m,
                        CodeAssembler::UncheckedParameter_f608(&raw mut m, 0),
                    )),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut m, 0)),
                )),
                &raw mut block2,
                &raw mut block3,
                branch_hint::kNone,
            );
            CodeAssembler::Bind(&raw mut m, &raw mut block2);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_object,
                CodeAssembler::IntPtrConstant(&raw mut m, 55),
            );
            CodeAssembler::Goto(&raw mut m, &raw mut block1);
            CodeAssembler::Bind(&raw mut m, &raw mut block3);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_object,
                CodeAssembler::IntPtrConstant(&raw mut m, 66),
            );
            CodeAssembler::Goto(&raw mut m, &raw mut block1);
        }
        CodeAssembler::Bind(&raw mut m, &raw mut block1);
        rt::check!(
            !CodeAssemblerTester::GenerateCode(&raw mut asm_tester).base.is_null(),
            V8_Fatal,
            c"!asm_tester.GenerateCode().is_null()"
        );
    }
}

pub static CodeAssemblerTest_TestOutOfScopeVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_TestOutOfScopeVariable_Test_test_info_() {
    *CodeAssemblerTest_TestOutOfScopeVariable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3e66_73e66);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOutOfScopeVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                422,
            ),
            __Cr_unique_ptr_3e66_73e66::release({
                *t_4.p() = make_unique_1b86();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_TestOutOfScopeVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_ExceptionHandler_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_ExceptionHandler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let kNumParams: i32 = 0;
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut var = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var,
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m, 0)),
            &raw mut m,
        );
        let _var = rt::guard(&raw mut var);
        let mut exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut exception,
            &raw mut m,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut var as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssemblerLabel::kDeferred,
        );
        let _exception = rt::guard(&raw mut exception);
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut m,
                &raw mut exception,
                &raw mut var,
            );
            let _handler = rt::guard(&raw mut handler);
            let context = CodeAssembler::HeapConstantNoHole_Context(
                &raw mut m,
                Handle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            CodeAssembler::CallRuntime_Object_TNode_Smi(
                &raw mut m,
                Runtime::kThrow,
                TNode_Object::new_Context(context),
                CodeAssembler::SmiConstant(&raw mut m, 2),
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut m,
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m, 1)),
        );
        CodeAssembler::Bind(&raw mut m, &raw mut exception);
        CodeAssembler::Return_TNode_Object(&raw mut m, TypedCodeAssemblerVariable_Object::value(&raw const var));
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let _cmp = CmpEQImpl_i32_i32(2, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
        rt::check!(_cmp, V8_Fatal, c"2 == (*ft.CallChecked<Smi>()).value()");
    }
}

pub static CodeAssemblerTest_ExceptionHandler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_ExceptionHandler_Test_test_info_() {
    *CodeAssemblerTest_ExceptionHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_849e);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExceptionHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                454,
            ),
            unique_ptr_849e::release({
                *t_4.p() = make_unique_ff78();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_ExceptionHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_TestCodeAssemblerCodeComment_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_test_info_() {
    *CodeAssemblerTest_TestCodeAssemblerCodeComment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c768);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCodeAssemblerCodeComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                477,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                477,
            ),
            unique_ptr_c768::release({
                *t_4.p() = make_unique_9687();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_TestCodeAssemblerCodeComment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_StaticAssert_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_StaticAssert_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::StaticAssert(
            &raw mut m,
            CodeAssembler::ReinterpretCast_BoolT(&raw mut m, CodeAssembler::Int32Constant(&raw mut m, 1).to_Node_ptr()),
            c"unknown position".as_ptr(),
        );
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_Handle_Code(&mut CodeAssemblerTester::GenerateCode(&raw mut asm_tester))];
    }
}

pub static CodeAssemblerTest_StaticAssert_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_StaticAssert_Test_test_info_() {
    *CodeAssemblerTest_StaticAssert_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e49e);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StaticAssert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                503,
            ),
            unique_ptr_e49e::release({
                *t_4.p() = make_unique_02c7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_StaticAssert_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _outer = rt::scoped(HandleScope::new(isolate));
        // This handle will keep alive the old optimized code below.
        let mut old_code = DirectHandle_Code::new();
        {
            let mut inner = HandleScope::new(isolate);
            let _inner = rt::guard(&raw mut inner);
            let mut new_code = DirectHandle_Code::new();
            {
                let mut asm_tester = rt::room!(CodeAssemblerTester);
                CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(1), c"test".as_ptr());
                let _asm_tester = rt::guard(&raw mut asm_tester);
                let mut m = CodeAssembler::new(CodeAssemblerTester::state(&raw mut asm_tester));
                let _m = rt::guard(&raw mut m);
                CodeAssembler::Return_TNode_Object(
                    &raw mut m,
                    TNode_Object::new_Smi(SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m, 42))),
                );
                new_code =
                    DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester));
            }
            let source: *const i8 = c"(function (a) {})".as_ptr();
            let function: Handle_JSFunction = {
                let mut t_1 = rt::room!(FunctionTester);
                FunctionTester::ctor(&raw mut t_1, isolate, source, 0);
                t_1.function
            };
            old_code = direct_handle_Code(
                JSFunction::code(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
                isolate,
            );
            JSFunction::UpdateCode(function.op_arrow().op_arrow(), isolate, new_code.op_deref(), UPDATE_WRITE_BARRIER);
            old_code = HandleScope::CloseAndEscape_Code_DirectHandle(&raw mut inner, old_code);
        }
        // The GC should correctly clear the stale dispatch table entry.
        Heap::CollectGarbage(
            Isolate::heap(isolate),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

pub static CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_test_info_() {
    *CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e4c);
        string::ctor_0(t_1.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearStaleDispatchHandleEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_6e4c::release({
                *t_4.p() = make_unique_da2e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTest_ClearStaleDispatchHandleEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}
