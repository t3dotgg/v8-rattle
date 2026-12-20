// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-breakpoints-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6f59_16f59, __Cr_unique_ptr_8f9f_48f9f, __Cr_unique_ptr_e412_de412, make_unique_T_712,
    unique_ptr_1668, unique_ptr_266e, unique_ptr_26f9, unique_ptr_2a73, unique_ptr_4b89, unique_ptr_4bd0,
    unique_ptr_5c13, unique_ptr_6767, unique_ptr_7035, unique_ptr_8021, unique_ptr_87d9, unique_ptr_9249,
    unique_ptr_a175, unique_ptr_aabc, unique_ptr_b3f1, unique_ptr_c6c5, unique_ptr_e55d, unique_ptr_eb23,
    unique_ptr_f0ca, unique_ptr_f4cb, unique_ptr_f7d0, unique_ptr_f835, unique_ptr_f87f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::empty::__empty;
use crate::lib::__vector::vector::{
    __Cr_vector_BreakLocation_10815, vector_BreakPoint, vector_BreakpointValues, vector_Location, vector_WasmValue,
    vector_i32,
};
use crate::lib::array::{__Cr_array_389e5, __Cr_array_b7f31};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpNEImpl_T_T_425_42c5b,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::codegen::signature::Signature;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpGTImpl_usize_i32};
use crate::src::debug::debug::{Debug, LastStepAction, StepAction, StepInto, StepOut, StepOver};
use crate::src::debug::debug_interface::{
    DebugDelegate, DebugDelegate_ActionAfterInstrumentation, ExceptionType, SetDebugDelegate,
};
use crate::src::debug::interface_types::Location;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    DebuggableStackFrameIterator, FrameSummary, FrameSummary_WasmFrameSummary, StackFrame, WasmFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::debug_objects::BreakPoint;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::value_type::{ValueType, kWasmF32, kWasmF64, kWasmI32, kWasmI64};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmScript};
use crate::src::wasm::wasm_opcodes::{
    kExprBlock, kExprBr, kExprBrIf, kExprCallFunction, kExprDrop, kExprEnd, kExprF32SConvertI32, kExprF64Const,
    kExprF64Div, kExprF64SConvertI64, kExprI32Add, kExprI32Const, kExprI32GeU, kExprI32Sub, kExprI64Const,
    kExprLocalGet, kExprLocalSet, kExprLoop, kExprNop, kExprReturn,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::wasm_macro_gen::ToByte_ModuleTypeIndex;
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_e173, CmpEQImpl_vector_i32_ref_vector_i32_ref};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn TranslateLocation(runner: *mut WasmRunnerBase, loc: *const Location) -> Location {
    // Convert locations from {func_index, offset_in_func} to
    // {0, offset_in_module}.
    let func_index = Location::GetLineNumber(loc);
    let func_offset =
        (*TestingModuleBuilder::GetFunctionAt(WasmRunnerBase::builder(runner), func_index)).code.offset() as i32;
    let offset = Location::GetColumnNumber(loc).wrapping_add(func_offset);
    {
        rt::local!(v_1, Location);
        Location::ctor_i32(v_1, 0, offset);
        *v_1
    }
}

pub unsafe fn CheckLocations(
    runner: *mut WasmRunnerBase,
    native_module: *const NativeModule,
    start: Location,
    end: Location,
    expected_locations_init: initializer_list<Location>,
) {
    let mut locations = __Cr_vector_BreakLocation_10815::new();
    let _locations = rt::guard(&raw mut locations);
    let mut expected_locations = vector_Location::new();
    let _expected_locations = rt::guard(&raw mut expected_locations);
    for loc in rt::values(expected_locations_init.begin(), expected_locations_init.end()) {
        vector_Location::__Cr_push_back_T_780bf(&raw mut expected_locations, TranslateLocation(runner, &raw const loc));
    }
    let success = WasmScript::GetPossibleBreakpoints(
        native_module,
        &TranslateLocation(runner, &raw const start),
        &TranslateLocation(runner, &raw const end),
        &raw mut locations,
    );
    rt::check!(success, V8_Fatal, c"success");
    rt::printf(
        c"got %d locations: ".as_ptr(),
        rt::va!(__Cr_vector_BreakLocation_10815::size(&raw const locations) as i32),
    );
    let mut i: usize = 0;
    let e = __Cr_vector_BreakLocation_10815::size(&raw const locations);
    while i != e {
        rt::printf(
            c"%s<%d,%d>".as_ptr(),
            rt::va!(
                if i == 0 { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                Location::GetLineNumber(
                    __Cr_vector_BreakLocation_10815::op_index(&raw mut locations, i) as *const Location
                ),
                Location::GetColumnNumber(
                    __Cr_vector_BreakLocation_10815::op_index(&raw mut locations, i) as *const Location
                )
            ),
        );
        i = i.wrapping_add(1);
    }
    rt::printf(c"\n".as_ptr(), rt::va!());
    let _cmp = CmpEQImpl_usize_usize(
        vector_Location::size(&raw const expected_locations),
        __Cr_vector_BreakLocation_10815::size(&raw const locations),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_locations.size() == locations.size()");
    let mut i: usize = 0;
    let e = __Cr_vector_BreakLocation_10815::size(&raw const locations);
    while i != e {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Location::GetLineNumber(vector_Location::op_index(&raw mut expected_locations, i)),
            Location::GetLineNumber(__Cr_vector_BreakLocation_10815::op_index(&raw mut locations, i) as *const Location),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_locations[i].GetLineNumber() == locations[i].GetLineNumber()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Location::GetColumnNumber(vector_Location::op_index(&raw mut expected_locations, i)),
            Location::GetColumnNumber(
                __Cr_vector_BreakLocation_10815::op_index(&raw mut locations, i) as *const Location
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_locations[i].GetColumnNumber() == locations[i].GetColumnNumber()");
        i = i.wrapping_add(1);
    }
}

pub unsafe fn CheckLocationsFail(
    runner: *mut WasmRunnerBase,
    native_module: *const NativeModule,
    start: Location,
    end: Location,
) {
    let mut locations = __Cr_vector_BreakLocation_10815::new();
    let _locations = rt::guard(&raw mut locations);
    let success = WasmScript::GetPossibleBreakpoints(
        native_module,
        &TranslateLocation(runner, &raw const start),
        &TranslateLocation(runner, &raw const end),
        &raw mut locations,
    );
    rt::check!(!success, V8_Fatal, c"!success");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler {
    pub base: DebugDelegate,
    pub isolate_: *mut Isolate,
    pub count_: i32,
    pub expected_breaks_: vector_BreakPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler_vtable {
    pub destroy: unsafe fn(*mut BreakHandler),
    pub delete: unsafe fn(*mut BreakHandler),
    pub ScriptCompiled: unsafe fn(*mut BreakHandler, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut BreakHandler, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation: unsafe fn(*mut BreakHandler, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut BreakHandler, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut BreakHandler, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut BreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for BreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandler) { BreakHandler::dtor(this) }
}

pub static BreakHandler_VTABLE: rt::Const<(rt::VTable<BreakHandler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BreakHandler_vtable {
        destroy: BreakHandler::dtor,
        delete: |p0| unsafe {
            BreakHandler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ScriptCompiled: |p0, p1, p2| unsafe {
            DebugDelegate::ScriptCompiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        BreakProgramRequested: |p0, p1, p2, p3| unsafe {
            BreakHandler::BreakProgramRequested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        BreakOnInstrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::BreakOnInstrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::ExceptionThrown(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
            )
        },
        IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::IsFunctionBlackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        ShouldBeSkipped: |p0, p1, p2, p3| unsafe {
            DebugDelegate::ShouldBeSkipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
            DebugDelegate::ShouldEnterFunction(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::BreakpointConditionEvaluated(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

pub type BreakHandler_Action = u32;
impl BreakHandler {
    pub const Continue: BreakHandler_Action = (LastStepAction as u32).wrapping_add(1);
    pub const StepOver: BreakHandler_Action = StepOver as u32;
    pub const StepInto: BreakHandler_Action = StepInto as u32;
    pub const StepOut: BreakHandler_Action = StepOut as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler_BreakPoint {
    pub position: i32,
    pub action: BreakHandler_Action,
    pub pre_action: __Cr_function_fn_d0930,
}

impl rt::Destroy for BreakHandler_BreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandler_BreakPoint) { BreakHandler_BreakPoint::dtor(this) }
}

impl BreakHandler_BreakPoint {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self {
            position: (*p1).position,
            action: (*p1).action,
            pre_action: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(&raw const (*p1).pre_action),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_d0930::dtor(&raw mut (*this).pre_action); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, position: i32, action: BreakHandler_Action) {
        (*this).position = position;
        (*this).action = action;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_31c48(
            &raw mut (*this).pre_action,
            BreakHandler_BreakPoint_ctor_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler_BreakPoint_ctor_Lambda {
    pub _empty: u8,
}

impl BreakHandler_BreakPoint {
    #[inline]
    pub unsafe fn new_i32(position: i32, action: BreakHandler_Action, pre_action: *mut __Cr_function_fn_d0930) -> Self {
        Self { position, action, pre_action: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(pre_action) }
    }
}

impl BreakHandler {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        expected_breaks: initializer_list<BreakHandler_BreakPoint>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = &raw const BreakHandler_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).count_ = 0;
        vector_BreakPoint::ctor_initializer_list_BreakPoint(&raw mut (*this).expected_breaks_, expected_breaks);
        SetDebugDelegate((*this).isolate_ as *mut crate::include::v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const BreakHandler_VTABLE.0.0.slots as *const rt::Table;
        // Check that all expected breakpoints have been hit.
        let _cmp = CmpEQImpl_i32_usize((*this).count_, vector_BreakPoint::size(&raw const (*this).expected_breaks_));
        rt::check!(_cmp, V8_Fatal, c"count_ == expected_breaks_.size()");
        SetDebugDelegate(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            std::ptr::null_mut::<DebugDelegate>(),
        );
        vector_BreakPoint::__Cr_dtor_ce9ca(&raw mut (*this).expected_breaks_);
        DebugDelegate::dtor(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const vector_i32,
        break_reasons: EnumSet<u8, i32>,
    ) {
        rt::printf(c"Break #%d\n".as_ptr(), rt::va!((*this).count_));
        let _cmp = CmpGTImpl_usize_i32(vector_BreakPoint::size(&raw const (*this).expected_breaks_), (*this).count_);
        rt::check!(_cmp, V8_Fatal, c"expected_breaks_.size() > count_");
        // Check the current position.
        rt::local!(frame_it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(frame_it, (*this).isolate_);
        let summ: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), DebuggableStackFrameIterator::frame(frame_it));
            *FrameSummary::AsWasm(t_1.live())
        };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_BreakPoint::op_index(&raw mut (*this).expected_breaks_, (*this).count_ as usize)).position,
            FrameSummary_WasmFrameSummary::code_offset(&raw const summ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_breaks_[count_].position == summ.code_offset()");
        __Cr_function_fn_d0930::call(
            &raw const (*vector_BreakPoint::op_index(&raw mut (*this).expected_breaks_, (*this).count_ as usize))
                .pre_action,
        );
        let next_action =
            (*vector_BreakPoint::op_index(&raw mut (*this).expected_breaks_, (*this).count_ as usize)).action;
        match next_action {
            Self::Continue => {}
            Self::StepOver | Self::StepInto | Self::StepOut => {
                Debug::PrepareStep(Isolate::debug((*this).isolate_), next_action as StepAction);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        (*this).count_ = (*this).count_.wrapping_add(1);
    }
}

pub unsafe fn SetBreakpoint(
    runner: *mut WasmRunnerBase,
    function_index: i32,
    byte_offset: i32,
    mut expected_set_byte_offset: i32,
) -> Handle<BreakPoint> {
    WasmRunnerBase::SwitchToDebug(runner);
    let func_offset =
        (*TestingModuleBuilder::GetFunctionAt(WasmRunnerBase::builder(runner), function_index)).code.offset() as i32;
    let mut code_offset = func_offset.wrapping_add(byte_offset);
    if expected_set_byte_offset == -1 {
        expected_set_byte_offset = byte_offset;
    }
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner));
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        WasmModuleObject::script(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        ),
        WasmRunnerBase::isolate(runner),
    );
    let break_point = Factory::NewBreakPoint(
        Isolate::factory(WasmRunnerBase::isolate(runner)),
        {
            let v_2 = *SetBreakpoint_break_index.p();
            *SetBreakpoint_break_index.p() = v_2.wrapping_add(1);
            v_2
        },
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(
                Isolate::factory(WasmRunnerBase::isolate(runner)) as *mut FactoryBase<Factory>
            ),
        ),
    );
    rt::check!(
        WasmScript::SetBreakPoint(
            script,
            &raw mut code_offset,
            DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(break_point)
        ),
        V8_Fatal,
        c"WasmScript::SetBreakPoint(script, &code_offset, break_point)"
    );
    break_point
}

pub static SetBreakpoint_break_index: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn ClearBreakpoint(
    runner: *mut WasmRunnerBase,
    function_index: i32,
    byte_offset: i32,
    break_point: DirectHandle<BreakPoint>,
) {
    let func_offset =
        (*TestingModuleBuilder::GetFunctionAt(WasmRunnerBase::builder(runner), function_index)).code.offset() as i32;
    let code_offset = func_offset.wrapping_add(byte_offset);
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner));
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        WasmModuleObject::script(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        ),
        WasmRunnerBase::isolate(runner),
    );
    rt::check!(
        WasmScript::ClearBreakPoint(script, code_offset, break_point),
        V8_Fatal,
        c"WasmScript::ClearBreakPoint(script, code_offset, break_point)"
    );
}

/// Wrapper with operator<<.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValWrapper {
    pub val: WasmValue,
}

impl WasmValWrapper {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        WasmValue::op_eq(&raw const (*this).val, &raw const (*other).val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandler {
    pub base: DebugDelegate,
    pub isolate_: *mut Isolate,
    pub count_: i32,
    pub expected_values_: vector_BreakpointValues,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandler_vtable {
    pub destroy: unsafe fn(*mut CollectValuesBreakHandler),
    pub delete: unsafe fn(*mut CollectValuesBreakHandler),
    pub ScriptCompiled: unsafe fn(*mut CollectValuesBreakHandler, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut CollectValuesBreakHandler, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation:
        unsafe fn(*mut CollectValuesBreakHandler, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut CollectValuesBreakHandler, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for CollectValuesBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectValuesBreakHandler) { CollectValuesBreakHandler::dtor(this) }
}

pub static CollectValuesBreakHandler_VTABLE: rt::Const<(rt::VTable<CollectValuesBreakHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectValuesBreakHandler_vtable {
            destroy: CollectValuesBreakHandler::dtor,
            delete: |p0| unsafe {
                CollectValuesBreakHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ScriptCompiled: |p0, p1, p2| unsafe {
                DebugDelegate::ScriptCompiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            BreakProgramRequested: |p0, p1, p2, p3| unsafe {
                CollectValuesBreakHandler::BreakProgramRequested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            BreakOnInstrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::BreakOnInstrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::ExceptionThrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                )
            },
            IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::IsFunctionBlackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            ShouldBeSkipped: |p0, p1, p2, p3| unsafe {
                DebugDelegate::ShouldBeSkipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
                DebugDelegate::ShouldEnterFunction(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::BreakpointConditionEvaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandler_BreakpointValues {
    pub locals: vector_WasmValue,
    pub stack: vector_WasmValue,
}

impl rt::Destroy for CollectValuesBreakHandler_BreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectValuesBreakHandler_BreakpointValues) {
        CollectValuesBreakHandler_BreakpointValues::dtor(this)
    }
}

impl CollectValuesBreakHandler_BreakpointValues {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_WasmValue::__Cr_ctor_T_b7b0f(&raw mut (*this).locals, &raw const (*p1).locals);
        vector_WasmValue::__Cr_ctor_T_b7b0f(&raw mut (*this).stack, &raw const (*p1).stack);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_WasmValue::__Cr_dtor_6810b(&raw mut (*this).stack);
        vector_WasmValue::__Cr_dtor_6810b(&raw mut (*this).locals);
    }
}

impl CollectValuesBreakHandler {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        expected_values: initializer_list<CollectValuesBreakHandler_BreakpointValues>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = &raw const CollectValuesBreakHandler_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).count_ = 0;
        vector_BreakpointValues::ctor_initializer_list_BreakpointValues(
            &raw mut (*this).expected_values_,
            expected_values,
        );
        SetDebugDelegate((*this).isolate_ as *mut crate::include::v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CollectValuesBreakHandler_VTABLE.0.0.slots as *const rt::Table;
        SetDebugDelegate(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            std::ptr::null_mut::<DebugDelegate>(),
        );
        vector_BreakpointValues::__Cr_dtor_69e8b(&raw mut (*this).expected_values_);
        DebugDelegate::dtor(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const vector_i32,
        break_reasons: EnumSet<u8, i32>,
    ) {
        rt::printf(c"Break #%d\n".as_ptr(), rt::va!((*this).count_));
        let _cmp =
            CmpGTImpl_usize_i32(vector_BreakpointValues::size(&raw const (*this).expected_values_), (*this).count_);
        rt::check!(_cmp, V8_Fatal, c"expected_values_.size() > count_");
        let expected = vector_BreakpointValues::op_index(&raw mut (*this).expected_values_, (*this).count_ as usize);
        (*this).count_ = (*this).count_.wrapping_add(1);
        let _handles = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(frame_it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(frame_it, (*this).isolate_);
        let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(frame_it) as *mut StackFrame);
        let debug_info = NativeModule::GetDebugInfo(WasmFrame::native_module(frame));
        let num_locals =
            DebugInfo::GetNumLocals(debug_info, StackFrame::pc(frame as *const StackFrame), (*this).isolate_);
        let _cmp = CmpEQImpl_usize_i32(vector_WasmValue::size(&raw const (*expected).locals), num_locals);
        rt::check!(_cmp, V8_Fatal, c"expected.locals.size() == num_locals");
        for i in 0..num_locals {
            let local_value = DebugInfo::GetLocalValue(
                debug_info,
                i,
                StackFrame::pc(frame as *const StackFrame),
                StackFrame::fp(frame as *const StackFrame),
                StackFrame::callee_fp(frame as *const StackFrame),
                (*this).isolate_,
            );
            let _cmp = CmpEQImpl_e173(
                &WasmValWrapper { val: *vector_WasmValue::op_index(&raw mut (*expected).locals, i as usize) },
                &WasmValWrapper { val: local_value },
            );
            rt::check!(_cmp, V8_Fatal, c"WasmValWrapper{expected.locals[i]} == WasmValWrapper{local_value}");
        }
        let stack_depth =
            DebugInfo::GetStackDepth(debug_info, StackFrame::pc(frame as *const StackFrame), (*this).isolate_);
        let _cmp = CmpEQImpl_usize_i32(vector_WasmValue::size(&raw const (*expected).stack), stack_depth);
        rt::check!(_cmp, V8_Fatal, c"expected.stack.size() == stack_depth");
        for i in 0..stack_depth {
            let stack_value = DebugInfo::GetStackValue(
                debug_info,
                i,
                StackFrame::pc(frame as *const StackFrame),
                StackFrame::fp(frame as *const StackFrame),
                StackFrame::callee_fp(frame as *const StackFrame),
                (*this).isolate_,
            );
            let _cmp = CmpEQImpl_e173(
                &WasmValWrapper { val: *vector_WasmValue::op_index(&raw mut (*expected).stack, i as usize) },
                &WasmValWrapper { val: stack_value },
            );
            rt::check!(_cmp, V8_Fatal, c"WasmValWrapper{expected.stack[i]} == WasmValWrapper{stack_value}");
        }
        Debug::PrepareStep(Isolate::debug((*this).isolate_), StepInto);
    }
}

/// Special template to explicitly cast to WasmValue.
pub unsafe fn MakeWasmVal_f64(arg: f64) -> WasmValue {
    rt::local!(v_1, WasmValue);
    WasmValue::ctor_f64(v_1, arg);
    *v_1
}

pub unsafe fn MakeWasmVal_f32(arg: f32) -> WasmValue {
    rt::local!(v_1, WasmValue);
    WasmValue::ctor_f32(v_1, arg);
    *v_1
}

pub unsafe fn MakeWasmVal_i32(arg: i32) -> WasmValue {
    rt::local!(v_1, WasmValue);
    WasmValue::ctor_i32(v_1, arg);
    *v_1
}

/// Translate long to i64 (ambiguous otherwise).
pub unsafe fn MakeWasmVal_isize(arg: isize) -> WasmValue {
    // NOLINT: allow long parameter
    rt::local!(v_1, WasmValue);
    WasmValue::ctor_isize(v_1, arg);
    *v_1
}

pub unsafe fn wasmVec(ret: *mut vector_WasmValue) {
    let mut arr =
        __Cr_array_389e5::<WasmValue, 20> { __elems_: [__empty { _empty: 0 }; 20], _of: std::marker::PhantomData };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_389e5::<WasmValue, 20>::begin(&raw mut arr),
        __Cr_array_389e5::<WasmValue, 20>::end(&raw mut arr),
    );
}

pub unsafe fn wasmVec_f64_f64(ret: *mut vector_WasmValue, args: f64, args_2: f64) {
    let mut arr = __Cr_array_b7f31::<WasmValue, 2> { __elems_: [MakeWasmVal_f64(args), MakeWasmVal_f64(args_2)] };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_b7f31::<WasmValue, 2>::begin(&raw mut arr),
        __Cr_array_b7f31::<WasmValue, 2>::end(&raw mut arr),
    );
}

pub unsafe fn wasmVec_f64(ret: *mut vector_WasmValue, args: f64) {
    let mut arr = __Cr_array_b7f31::<WasmValue, 1> { __elems_: [MakeWasmVal_f64(args)] };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_b7f31::<WasmValue, 1>::begin(&raw mut arr),
        __Cr_array_b7f31::<WasmValue, 1>::end(&raw mut arr),
    );
}

pub unsafe fn wasmVec_f32(ret: *mut vector_WasmValue, args: f32) {
    let mut arr = __Cr_array_b7f31::<WasmValue, 1> { __elems_: [MakeWasmVal_f32(args)] };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_b7f31::<WasmValue, 1>::begin(&raw mut arr),
        __Cr_array_b7f31::<WasmValue, 1>::end(&raw mut arr),
    );
}

pub unsafe fn wasmVec_i32_isize_f32_f64(
    ret: *mut vector_WasmValue,
    args: i32,
    args_2: isize,
    args_3: f32,
    args_4: f64,
) {
    let mut arr = __Cr_array_b7f31::<WasmValue, 4> {
        __elems_: [MakeWasmVal_i32(args), MakeWasmVal_isize(args_2), MakeWasmVal_f32(args_3), MakeWasmVal_f64(args_4)],
    };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_b7f31::<WasmValue, 4>::begin(&raw mut arr),
        __Cr_array_b7f31::<WasmValue, 4>::end(&raw mut arr),
    );
}

pub unsafe fn wasmVec_i32(ret: *mut vector_WasmValue, args: i32) {
    let mut arr = __Cr_array_b7f31::<WasmValue, 1> { __elems_: [MakeWasmVal_i32(args)] };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_b7f31::<WasmValue, 1>::begin(&raw mut arr),
        __Cr_array_b7f31::<WasmValue, 1>::end(&raw mut arr),
    );
}

pub unsafe fn wasmVec_isize(ret: *mut vector_WasmValue, args: isize) {
    let mut arr = __Cr_array_b7f31::<WasmValue, 1> { __elems_: [MakeWasmVal_isize(args)] };
    vector_WasmValue::__Cr_ctor_T_T_211_53e97(
        ret,
        __Cr_array_b7f31::<WasmValue, 1>::begin(&raw mut arr),
        __Cr_array_b7f31::<WasmValue, 1>::end(&raw mut arr),
    );
}

pub unsafe fn GetIntReturnValue(retval: MaybeDirectHandle<Object>) -> i32 {
    rt::check!(!retval.is_null(), V8_Fatal, c"!retval.is_null()");
    let mut result: i32 = 0;
    rt::check!(
        Object::ToInt32(retval.ToHandleChecked().internal_op_deref_const_1a7e3(), &raw mut result),
        V8_Fatal,
        c"Object::ToInt32(*retval.ToHandleChecked(), &result)"
    );
    result
}

pub unsafe fn RunWasm_WasmCollectPossibleBreakpoints(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprNop as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner as *mut WasmRunnerBase))
        .internal_op_deref_const_6bcd5();
    let mut native_module =
        WasmModuleObject::native_module(WasmInstanceObject::module_object(instance.op_arrow()).op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let _locations = rt::scoped(vector_Location::new());
    // Check all locations for function 0.
    {
        rt::local!(t_3, [Location; 5]);
        CheckLocations(
            runner as *mut WasmRunnerBase,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v_1, Location);
                Location::ctor_i32(v_1, 0, 0);
                *v_1
            },
            {
                rt::local!(v_2, Location);
                Location::ctor_i32(v_2, 0, 10);
                *v_2
            },
            initializer_list::<Location> {
                __begin_: {
                    Location::ctor_i32(t_3 as *mut Location, 0, 1);
                    Location::ctor_i32((t_3 as *mut Location).add(1), 0, 2);
                    Location::ctor_i32((t_3 as *mut Location).add(2), 0, 4);
                    Location::ctor_i32((t_3 as *mut Location).add(3), 0, 6);
                    Location::ctor_i32((t_3 as *mut Location).add(4), 0, 7);
                    t_3
                } as *const Location,
                __size_: 5,
            },
        );
    }
    // Check a range ending at an instruction.
    {
        let mut t_6 = rt::room!([Location; 1]);
        CheckLocations(
            runner as *mut WasmRunnerBase,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v_4, Location);
                Location::ctor_i32(v_4, 0, 2);
                *v_4
            },
            {
                rt::local!(v_5, Location);
                Location::ctor_i32(v_5, 0, 4);
                *v_5
            },
            initializer_list::<Location> {
                __begin_: {
                    Location::ctor_i32(&raw mut t_6 as *mut Location, 0, 2);
                    &raw mut t_6
                } as *const Location,
                __size_: 1,
            },
        );
    }
    // Check a range ending one behind an instruction.
    {
        let mut t_9 = rt::room!([Location; 2]);
        CheckLocations(
            runner as *mut WasmRunnerBase,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v_7, Location);
                Location::ctor_i32(v_7, 0, 2);
                *v_7
            },
            {
                rt::local!(v_8, Location);
                Location::ctor_i32(v_8, 0, 5);
                *v_8
            },
            initializer_list::<Location> {
                __begin_: {
                    Location::ctor_i32(&raw mut t_9 as *mut Location, 0, 2);
                    Location::ctor_i32((&raw mut t_9 as *mut Location).add(1), 0, 4);
                    &raw mut t_9
                } as *const Location,
                __size_: 2,
            },
        );
    }
    // Check a range starting at an instruction.
    {
        let mut t_12 = rt::room!([Location; 1]);
        CheckLocations(
            runner as *mut WasmRunnerBase,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v_10, Location);
                Location::ctor_i32(v_10, 0, 7);
                *v_10
            },
            {
                rt::local!(v_11, Location);
                Location::ctor_i32(v_11, 0, 8);
                *v_11
            },
            initializer_list::<Location> {
                __begin_: {
                    Location::ctor_i32(&raw mut t_12 as *mut Location, 0, 7);
                    &raw mut t_12
                } as *const Location,
                __size_: 1,
            },
        );
    }
    // Check from an instruction to beginning of next function.
    {
        let mut t_15 = rt::room!([Location; 1]);
        CheckLocations(
            runner as *mut WasmRunnerBase,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v_13, Location);
                Location::ctor_i32(v_13, 0, 7);
                *v_13
            },
            {
                rt::local!(v_14, Location);
                Location::ctor_i32(v_14, 0, 10);
                *v_14
            },
            initializer_list::<Location> {
                __begin_: {
                    Location::ctor_i32(&raw mut t_15 as *mut Location, 0, 7);
                    &raw mut t_15
                } as *const Location,
                __size_: 1,
            },
        );
    }
    // Check from end of one function (no valid instruction position) to beginning
    // of next function. Must be empty, but not fail.
    CheckLocations(
        runner as *mut WasmRunnerBase,
        CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
        {
            rt::local!(v_16, Location);
            Location::ctor_i32(v_16, 0, 8);
            *v_16
        },
        {
            rt::local!(v_17, Location);
            Location::ctor_i32(v_17, 0, 10);
            *v_17
        },
        initializer_list::<Location>::new(),
    );
    // Check from one after the end of the function. Must fail.
    CheckLocationsFail(
        runner as *mut WasmRunnerBase,
        CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
        {
            rt::local!(v_18, Location);
            Location::ctor_i32(v_18, 0, 9);
            *v_18
        },
        {
            rt::local!(v_19, Location);
            Location::ctor_i32(v_19, 0, 10);
            *v_19
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmCollectPossibleBreakpoints(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmCollectPossibleBreakpoints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            unique_ptr_c6c5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test,
                >::internal_new_7804f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmCollectPossibleBreakpoints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmCollectPossibleBreakpoints(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9249);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmCollectPossibleBreakpoints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            unique_ptr_9249::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test,
                >::internal_new_8aab8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmCollectPossibleBreakpoints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmSimpleBreak(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprNop as u8,
                kExprI32Const as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        4,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, [BreakHandler_BreakPoint; 1]);
        BreakHandler_BreakPoint::ctor(t_1.p() as *mut BreakHandler_BreakPoint, 4, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmSimpleBreak(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c13);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmSimpleBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            unique_ptr_5c13::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test>>(
                    TestFactoryImpl::<WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test>::internal_new_42c21(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleBreak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmSimpleBreak(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aabc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmSimpleBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            unique_ptr_aabc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test>>(
                    TestFactoryImpl::<WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test>::internal_new_ed536(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleBreak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmNonBreakablePosition(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((1024i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
            ] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, [BreakHandler_BreakPoint; 1]);
        BreakHandler_BreakPoint::ctor(t_1.p() as *mut BreakHandler_BreakPoint, 4, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1024, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"1024 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmNonBreakablePosition(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b3f1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmNonBreakablePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            unique_ptr_b3f1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test,
                >::internal_new_6a52d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmNonBreakablePosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmNonBreakablePosition(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bd0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmNonBreakablePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            unique_ptr_4bd0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test,
                >::internal_new_f7d1a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmNonBreakablePosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmSimpleStepping(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first I32Const.
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    // I32Const
    // I32Const
    // I32Add
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, [BreakHandler_BreakPoint; 3]);
        let a_2 = t_1.p() as *mut BreakHandler_BreakPoint;
        BreakHandler_BreakPoint::ctor(a_2, 1, BreakHandler::StepOver);
        BreakHandler_BreakPoint::ctor(a_2.add(1), 3, BreakHandler::StepOver);
        BreakHandler_BreakPoint::ctor(a_2.add(2), 5, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 3,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmSimpleStepping(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmSimpleStepping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_4b89::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test,
                >::internal_new_ca9d1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmSimpleStepping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmSimpleStepping(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1668);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmSimpleStepping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_1668::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test,
                >::internal_new_c4aff());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmSimpleStepping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmStepInAndOut(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(runner, execution_tier);
    let _runner = rt::guard(runner);
    WasmRunnerBase::SwitchToDebug(runner as *mut WasmRunnerBase);
    let f2 = WasmRunnerBase::NewFunction_void(runner as *mut WasmRunnerBase, std::ptr::null::<i8>());
    WasmFunctionCompiler::AllocateLocal(f2, kWasmI32.to_ValueType());
    // Call f2 via indirect call, because a direct call requires f2 to exist when
    // we compile main, but we need to compile main first so that the order of
    // functions in the code section matches the function indexes.

    // return arg0
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprReturn as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    // for (int i = 0; i < 10; ++i) { f2(i); }
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        f2,
        initializer_list::<u8> {
            __begin_: &[
                kExprLoop as u8,
                kVoidCode,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                10 & (1u8 << 7).wrapping_sub(1),
                kExprI32GeU as u8,
                kExprBrIf as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                kExprI32Sub as u8,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kExprCallFunction as u8,
                WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as u8,
                kExprDrop as u8,
                kExprBr as u8,
                1u8,
                kExprEnd as u8,
            ] as *const [u8; 24] as *const u8,
            __size_: 24,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmFunctionCompiler::function_index(f2),
    );
    // Set first breakpoint on the LocalGet (offset 19) before the Call.
    SetBreakpoint(runner as *mut WasmRunnerBase, WasmFunctionCompiler::function_index(f2) as i32, 19, 19);
    // LocalGet
    // Call
    // in f2
    // After Call
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, [BreakHandler_BreakPoint; 4]);
        let a_2 = t_1.p() as *mut BreakHandler_BreakPoint;
        BreakHandler_BreakPoint::ctor(a_2, 19, BreakHandler::StepInto);
        BreakHandler_BreakPoint::ctor(a_2.add(1), 21, BreakHandler::StepInto);
        BreakHandler_BreakPoint::ctor(a_2.add(2), 1, BreakHandler::StepOut);
        BreakHandler_BreakPoint::ctor(a_2.add(3), 23, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 4,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    rt::check!(
        !Execution::Call(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
            global,
            base_Vector_d161b::<DirectHandle<Object>>::new()
        )
        .base
        .is_null(),
        V8_Fatal,
        c"!Execution::Call(isolate, main_fun_wrapper, global, {}).is_null()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmStepInAndOut(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8021);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmStepInAndOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_8021::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test>>(
                    TestFactoryImpl::<WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test>::internal_new_b21f1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmStepInAndOut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmStepInAndOut(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmStepInAndOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_f7d0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test,
                >::internal_new_664a9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmStepInAndOut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmGetLocalsAndStack(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_97b6d<(), i32>);
    wasm_WasmRunner_97b6d::<(), i32>::wasm_ctor_TestExecutionTier_91_7efb6(runner, execution_tier);
    let _runner = rt::guard(runner);
    WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmI64.to_ValueType());
    WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmF32.to_ValueType());
    WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmF64.to_ValueType());
    // set [1] to 17
    // set [2] to <arg0> = 7
    // set [3] to <arg1>/2 = 8.5
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                17 & (1u8 << 7).wrapping_sub(1),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                0u8,
                kExprF32SConvertI32 as u8,
                kExprLocalSet as u8,
                2u8,
                kExprLocalGet as u8,
                1u8,
                kExprF64SConvertI64 as u8,
                kExprF64Const as u8,
                base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 24) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 32) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 40) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 48) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 56) as u8,
                kExprF64Div as u8,
                kExprLocalSet as u8,
                3u8,
            ] as *const [u8; 24] as *const u8,
            __size_: 24,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first instruction (7 bytes for local decls: num
    // entries + 3x<count, type>).
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        7,
        7,
    );
    // params + locals          stack
    // 0: i64.const[17]
    // 1: set_local[1]
    // 2: get_local[0]
    // 3: f32.convert_s
    // 4: set_local[2]
    // 5: get_local[1]
    // 6: f64.convert_s
    // 7: f64.const[2]
    // 8: f64.div
    // 9: set_local[3]
    // 10: end
    rt::local!(break_handler, CollectValuesBreakHandler);
    {
        rt::temp!(t_1, [CollectValuesBreakHandler_BreakpointValues; 11]);
        let a_2 = t_1.p() as *mut CollectValuesBreakHandler_BreakpointValues;
        wasmVec_i32_isize_f32_f64(&raw mut (*a_2).locals, 7, 0, 0.0, 0.0);
        wasmVec(&raw mut (*a_2).stack);
        let v_3 = a_2.add(1);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_3).locals, 7, 0, 0.0, 0.0);
        wasmVec_isize(&raw mut (*v_3).stack, 17);
        let v_4 = a_2.add(2);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_4).locals, 7, 17, 0.0, 0.0);
        wasmVec(&raw mut (*v_4).stack);
        let v_5 = a_2.add(3);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_5).locals, 7, 17, 0.0, 0.0);
        wasmVec_i32(&raw mut (*v_5).stack, 7);
        let v_6 = a_2.add(4);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_6).locals, 7, 17, 0.0, 0.0);
        wasmVec_f32(&raw mut (*v_6).stack, 7.0);
        let v_7 = a_2.add(5);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_7).locals, 7, 17, 7.0, 0.0);
        wasmVec(&raw mut (*v_7).stack);
        let v_8 = a_2.add(6);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_8).locals, 7, 17, 7.0, 0.0);
        wasmVec_isize(&raw mut (*v_8).stack, 17);
        let v_9 = a_2.add(7);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_9).locals, 7, 17, 7.0, 0.0);
        wasmVec_f64(&raw mut (*v_9).stack, 17.0);
        let v_10 = a_2.add(8);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_10).locals, 7, 17, 7.0, 0.0);
        wasmVec_f64_f64(&raw mut (*v_10).stack, 17.0, 2.0);
        let v_11 = a_2.add(9);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_11).locals, 7, 17, 7.0, 0.0);
        wasmVec_f64(&raw mut (*v_11).stack, 8.5);
        let v_12 = a_2.add(10);
        wasmVec_i32_isize_f32_f64(&raw mut (*v_12).locals, 7, 17, 7.0, 8.5);
        wasmVec(&raw mut (*v_12).stack);
        CollectValuesBreakHandler::ctor(
            break_handler,
            isolate,
            initializer_list::<CollectValuesBreakHandler_BreakpointValues> {
                __begin_: t_1.live() as *const CollectValuesBreakHandler_BreakpointValues,
                __size_: 11,
            },
        );
    }
    let _break_handler = rt::guard(break_handler);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let mut args: [DirectHandle<Object>; 1] =
        [DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(7), isolate))];
    rt::check!(
        !Execution::Call(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
            global,
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object()
        )
        .base
        .is_null(),
        V8_Fatal,
        c"!Execution::Call(isolate, main_fun_wrapper, global, base::VectorOf(args)) .is_null()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmGetLocalsAndStack(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmGetLocalsAndStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            unique_ptr_2a73::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test,
                >::internal_new_5e4a9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmGetLocalsAndStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmGetLocalsAndStack(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e55d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmGetLocalsAndStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            unique_ptr_e55d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test,
                >::internal_new_0accb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmGetLocalsAndStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmRemoveBreakPoint(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprI32Const as u8,
                14 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut to_delete = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        4,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_3, __Cr_function_fn_d0930);
        rt::temp!(t_1, [BreakHandler_BreakPoint; 3]);
        let a_2 = t_1.p() as *mut BreakHandler_BreakPoint;
        BreakHandler_BreakPoint::ctor(a_2, 1, BreakHandler::Continue);
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8020c(
            t_3.p(),
            RunWasm_WasmRemoveBreakPoint_Lambda { runner, to_delete: &raw mut to_delete },
        );
        *a_2.add(1) = BreakHandler_BreakPoint::new_i32(2, BreakHandler::Continue, t_3.live());
        BreakHandler_BreakPoint::ctor(a_2.add(2), 4, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 3,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRemoveBreakPoint(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6767);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmRemoveBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_6767::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test,
                >::internal_new_5b865());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveBreakPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRemoveBreakPoint(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f87f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmRemoveBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_f87f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test,
                >::internal_new_6a74e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveBreakPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_WasmRemoveBreakPoint_Lambda {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub to_delete: *mut Handle<BreakPoint>,
}

impl RunWasm_WasmRemoveBreakPoint_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        ClearBreakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(*(*this).to_delete),
        );
    }
}

pub unsafe fn RunWasm_WasmRemoveLastBreakPoint(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprI32Const as u8,
                14 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut to_delete = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_3, __Cr_function_fn_d0930);
        rt::temp!(t_1, [BreakHandler_BreakPoint; 2]);
        let a_2 = t_1.p() as *mut BreakHandler_BreakPoint;
        BreakHandler_BreakPoint::ctor(a_2, 1, BreakHandler::Continue);
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_d90a9(
            t_3.p(),
            RunWasm_WasmRemoveLastBreakPoint_Lambda { runner, to_delete: &raw mut to_delete },
        );
        *a_2.add(1) = BreakHandler_BreakPoint::new_i32(2, BreakHandler::Continue, t_3.live());
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 2,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRemoveLastBreakPoint(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f59_16f59);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmRemoveLastBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            __Cr_unique_ptr_6f59_16f59::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test,
                >::internal_new_d4a21());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveLastBreakPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRemoveLastBreakPoint(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_87d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmRemoveLastBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            unique_ptr_87d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test,
                >::internal_new_60956());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveLastBreakPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_WasmRemoveLastBreakPoint_Lambda {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub to_delete: *mut Handle<BreakPoint>,
}

impl RunWasm_WasmRemoveLastBreakPoint_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        ClearBreakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(*(*this).to_delete),
        );
    }
}

pub unsafe fn RunWasm_WasmRemoveAllBreakPoint(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprNop as u8,
                kExprI32Const as u8,
                14 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    let mut bp1 = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    let mut bp2 = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut bp3 = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, __Cr_function_fn_d0930);
        rt::temp!(t_2, [BreakHandler_BreakPoint; 1]);
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_d8779(
            t_1.p(),
            RunWasm_WasmRemoveAllBreakPoint_Lambda { runner, bp1: &raw mut bp1, bp2: &raw mut bp2, bp3: &raw mut bp3 },
        );
        *t_2.p() = [BreakHandler_BreakPoint::new_i32(1, BreakHandler::Continue, t_1.live())];
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_2.live() as *const [BreakHandler_BreakPoint; 1] as *const BreakHandler_BreakPoint,
                __size_: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRemoveAllBreakPoint(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7035);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmRemoveAllBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            unique_ptr_7035::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test,
                >::internal_new_66a8a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmRemoveAllBreakPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRemoveAllBreakPoint(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4cb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmRemoveAllBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            unique_ptr_f4cb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test,
                >::internal_new_61974());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmRemoveAllBreakPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_WasmRemoveAllBreakPoint_Lambda {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub bp1: *mut Handle<BreakPoint>,
    pub bp2: *mut Handle<BreakPoint>,
    pub bp3: *mut Handle<BreakPoint>,
}

impl RunWasm_WasmRemoveAllBreakPoint_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        ClearBreakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            1,
            DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(*(*this).bp1),
        );
        ClearBreakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(*(*this).bp3),
        );
        ClearBreakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            2,
            DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(*(*this).bp2),
        );
    }
}

pub unsafe fn RunWasm_WasmBreakInPostMVP(execution_tier: TestExecutionTier) {
    // This test checks that we don't fail if experimental / post-MVP opcodes are
    // being used. There was a bug where we were trying to update the "detected"
    // features set, but we were passing a nullptr when compiling with
    // breakpoints.
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    // [] -> [i32, i32]
    let mut sig_types: [ValueType; 2] = [kWasmI32.to_ValueType(), kWasmI32.to_ValueType()];
    let sig = Signature::<ValueType>::new(2, 0, &raw mut sig_types as *const ValueType);
    let sig_idx =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(runner as *mut WasmRunnerBase), &raw const sig);
    let kReturn: i32 = 13;
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                ToByte_ModuleTypeIndex(sig_idx),
                kExprI32Const as u8,
                13 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                23 & (1u8 << 7).wrapping_sub(1),
                kExprEnd as u8,
                kExprDrop as u8,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, [BreakHandler_BreakPoint; 1]);
        BreakHandler_BreakPoint::ctor(t_1.p() as *mut BreakHandler_BreakPoint, 3, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(kReturn, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"kReturn == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBreakInPostMVP(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f835);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmBreakInPostMVP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            unique_ptr_f835::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test,
                >::internal_new_f6566());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmBreakInPostMVP_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBreakInPostMVP(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e412_de412);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmBreakInPostMVP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            __Cr_unique_ptr_e412_de412::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test,
                >::internal_new_b1a62());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmBreakInPostMVP_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Regress10889(execution_tier: TestExecutionTier) {
    rt::local!(scope_print_wasm_code0, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_print_wasm_code0, &raw mut (*v8_flags.p()).print_wasm_code, true);
    let _scope_print_wasm_code0 = rt::guard(scope_print_wasm_code0);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
            __size_: 2,
        },
    );
    SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test),
    pub Setup:
        unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress10889(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Regress10889".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            unique_ptr_f0ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test>>(
                    TestFactoryImpl::<WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test>::internal_new_55978(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_Regress10889_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress10889(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Regress10889".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            unique_ptr_26f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test>>(
                    TestFactoryImpl::<WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test>::internal_new_d7782(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_Regress10889_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmBreakpointMultipleScripts(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprNop as u8,
                kExprI32Const as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    WasmRunnerBase::SwitchToDebug(runner as *mut WasmRunnerBase);
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner as *mut WasmRunnerBase));
    let module_object = DirectHandle::<WasmModuleObject>::internal_new_T_Isolate_ptr_439a9(
        WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let script1 = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        WasmModuleObject::script(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut native_module = CppGCManaged::<NativeModule>::get::<
        { TypeIdForManaged::<NativeModule>::internal_value_51f52 },
    >(
        WasmModuleObject::managed_native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .op_arrow(),
    );
    let _native_module = rt::guard(&raw mut native_module);
    let script2 = WasmEngine::GetOrCreateScript(
        GetWasmEngine(),
        isolate,
        &raw const native_module,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"custom://other-url.wasm".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Script>(
        script1.internal_op_deref_const_6bcd5(),
        script2.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*script1 != *script2");
    let func_offset = (*TestingModuleBuilder::GetFunctionAt(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
    ))
    .code
    .offset() as i32;
    let mut code_offset = func_offset.wrapping_add(1);
    let bp1 = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
        Isolate::factory(isolate),
        1,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    ));
    let bp2 = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
        Isolate::factory(isolate),
        2,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    ));
    let bp3 = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
        Isolate::factory(isolate),
        3,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    ));
    // Set two breakpoints at the same offset on script1, and one on script2.
    rt::check!(
        WasmScript::SetBreakPoint(script1, &raw mut code_offset, bp1),
        V8_Fatal,
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp1)"
    );
    rt::check!(
        WasmScript::SetBreakPoint(script1, &raw mut code_offset, bp2),
        V8_Fatal,
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp2)"
    );
    rt::check!(
        WasmScript::SetBreakPoint(script2, &raw mut code_offset, bp3),
        V8_Fatal,
        c"WasmScript::SetBreakPoint(script2, &code_offset, bp3)"
    );
    // Clearing bp1 (on script1) and bp3 (on script2) must leave bp2 active on
    // script1.
    rt::check!(
        WasmScript::ClearBreakPoint(script1, code_offset, bp1),
        V8_Fatal,
        c"WasmScript::ClearBreakPoint(script1, code_offset, bp1)"
    );
    rt::check!(
        WasmScript::ClearBreakPoint(script2, code_offset, bp3),
        V8_Fatal,
        c"WasmScript::ClearBreakPoint(script2, code_offset, bp3)"
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t_1, [BreakHandler_BreakPoint; 1]);
        BreakHandler_BreakPoint::ctor(t_1.p() as *mut BreakHandler_BreakPoint, 1, BreakHandler::Continue);
        BreakHandler::ctor(
            count_breaks,
            isolate,
            initializer_list::<BreakHandler_BreakPoint> {
                __begin_: t_1.live() as *const BreakHandler_BreakPoint,
                __size_: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let mut retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
    // Clearing the last remaining breakpoint (bp2 on script1) must remove it
    // from DebugInfo, and clearing again must return false.
    rt::check!(
        WasmScript::ClearBreakPoint(script1, code_offset, bp2),
        V8_Fatal,
        c"WasmScript::ClearBreakPoint(script1, code_offset, bp2)"
    );
    rt::check!(
        !WasmScript::ClearBreakPoint(script1, code_offset, bp2),
        V8_Fatal,
        c"!WasmScript::ClearBreakPoint(script1, code_offset, bp2)"
    );
    retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBreakpointMultipleScripts(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmBreakpointMultipleScripts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_eb23::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test,
                >::internal_new_75a24());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmBreakpointMultipleScripts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBreakpointMultipleScripts(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a175);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmBreakpointMultipleScripts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_a175::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test,
                >::internal_new_3c709());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmBreakpointMultipleScripts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandler {
    pub base: DebugDelegate,
    pub isolate_: *mut Isolate,
    pub skipped_offset_: i32,
    pub hit_offsets_: *mut vector_i32,
    pub hit_breakpoint_ids_: *mut vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandler_vtable {
    pub destroy: unsafe fn(*mut SkipListBreakHandler),
    pub delete: unsafe fn(*mut SkipListBreakHandler),
    pub ScriptCompiled: unsafe fn(*mut SkipListBreakHandler, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut SkipListBreakHandler, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation:
        unsafe fn(*mut SkipListBreakHandler, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut SkipListBreakHandler, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut SkipListBreakHandler, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut SkipListBreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for SkipListBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SkipListBreakHandler) { SkipListBreakHandler::dtor(this) }
}

pub static SkipListBreakHandler_VTABLE: rt::Const<(rt::VTable<SkipListBreakHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SkipListBreakHandler_vtable {
            destroy: SkipListBreakHandler::dtor,
            delete: |p0| unsafe {
                SkipListBreakHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ScriptCompiled: |p0, p1, p2| unsafe {
                DebugDelegate::ScriptCompiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            BreakProgramRequested: |p0, p1, p2, p3| unsafe {
                SkipListBreakHandler::BreakProgramRequested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            BreakOnInstrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::BreakOnInstrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::ExceptionThrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                )
            },
            IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::IsFunctionBlackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            ShouldBeSkipped: |p0, p1, p2, p3| unsafe {
                SkipListBreakHandler::ShouldBeSkipped(p0, rt::same_bytes(p1), p2, p3)
            },
            ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
                DebugDelegate::ShouldEnterFunction(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::BreakpointConditionEvaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

impl SkipListBreakHandler {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        skipped_offset: i32,
        hit_offsets: *mut vector_i32,
        hit_breakpoint_ids: *mut vector_i32,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = &raw const SkipListBreakHandler_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).skipped_offset_ = skipped_offset;
        (*this).hit_offsets_ = hit_offsets;
        (*this).hit_breakpoint_ids_ = hit_breakpoint_ids;
        SetDebugDelegate((*this).isolate_ as *mut crate::include::v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SkipListBreakHandler_VTABLE.0.0.slots as *const rt::Table;
        SetDebugDelegate(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            std::ptr::null_mut::<DebugDelegate>(),
        );
        DebugDelegate::dtor(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn ShouldBeSkipped(
        this: *mut Self,
        script: Local<crate::src::debug::debug_interface::Script>,
        line: i32,
        column: i32,
    ) -> bool {
        line == 0 && column == (*this).skipped_offset_
    }

    #[inline]
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        paused_context: Local<Context>,
        inspector_break_points_hit: *const vector_i32,
        break_reasons: EnumSet<u8, i32>,
    ) {
        rt::local!(frame_it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(frame_it, (*this).isolate_);
        let summ: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), DebuggableStackFrameIterator::frame(frame_it));
            *FrameSummary::AsWasm(t_1.live())
        };
        vector_i32::__Cr_push_back_T_780bf(
            (*this).hit_offsets_,
            FrameSummary_WasmFrameSummary::code_offset(&raw const summ),
        );
        for id in rt::values(
            vector_i32::begin_const(inspector_break_points_hit).__i_,
            vector_i32::end_const(inspector_break_points_hit).__i_,
        ) {
            vector_i32::__Cr_push_back_T_7444b((*this).hit_breakpoint_ids_, id);
        }
        if vector_i32::size((*this).hit_offsets_) == 1 {
            Debug::PrepareStep(Isolate::debug((*this).isolate_), StepOver);
        }
    }
}

pub unsafe fn RunWasm_WasmSteppingWithSkipListHitsBreakpoint(execution_tier: TestExecutionTier) {
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::WrapCode(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first I32Const (offset 1) and second I32Const
    // (offset 3).
    let bp1 = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    let bp2 = SetBreakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    let func_offset = (*TestingModuleBuilder::GetFunctionAt(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
    ))
    .code
    .offset() as i32;
    let skipped_module_offset = func_offset.wrapping_add(3);
    let mut hit_offsets = vector_i32::new();
    let _hit_offsets = rt::guard(&raw mut hit_offsets);
    let mut hit_breakpoint_ids = vector_i32::new();
    let _hit_breakpoint_ids = rt::guard(&raw mut hit_breakpoint_ids);
    rt::local!(handler, SkipListBreakHandler);
    SkipListBreakHandler::ctor(
        handler,
        isolate,
        skipped_module_offset,
        &raw mut hit_offsets,
        &raw mut hit_breakpoint_ids,
    );
    let _handler = rt::guard(handler);
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::contexts::Context::global_object(Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(main_fun_wrapper),
        global,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(14, GetIntReturnValue(retval));
    rt::check!(_cmp, V8_Fatal, c"14 == GetIntReturnValue(retval)");
    // Stepping from offset 1 with offset 3 in the skip list must still pause at
    // the user breakpoint at offset 3 and report both breakpoints as hit.
    rt::local!(expected_offsets, vector_i32);
    vector_i32::__Cr_ctor_T_494ed(
        expected_offsets,
        initializer_list::<i32> { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
    );
    let _expected_offsets = rt::guard(expected_offsets);
    rt::local!(expected_bp_ids, vector_i32);
    vector_i32::__Cr_ctor_T_494ed(
        expected_bp_ids,
        initializer_list::<i32> {
            __begin_: &[
                BreakPoint::id(bp1.internal_op_arrow_const_e867b().op_arrow()),
                BreakPoint::id(bp2.internal_op_arrow_const_e867b().op_arrow()),
            ] as *const [i32; 2] as *const i32,
            __size_: 2,
        },
    );
    let _expected_bp_ids = rt::guard(expected_bp_ids);
    let _cmp = CmpEQImpl_vector_i32_ref_vector_i32_ref(expected_offsets, &raw const hit_offsets);
    rt::check!(_cmp, V8_Fatal, c"expected_offsets == hit_offsets");
    let _cmp = CmpEQImpl_vector_i32_ref_vector_i32_ref(expected_bp_ids, &raw const hit_breakpoint_ids);
    rt::check!(_cmp, V8_Fatal, c"expected_bp_ids == hit_breakpoint_ids");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_WasmSteppingWithSkipListHitsBreakpoint(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_266e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            unique_ptr_266e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test,
                >::internal_new_094cc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub SetUp: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub TearDown: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub TestBody: unsafe fn(*mut WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test),
    pub Setup: unsafe fn(
        *mut WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_vtable {
        destroy: WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test::dtor,
        delete: |p0| unsafe {
            WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_WasmSteppingWithSkipListHitsBreakpoint(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_test_info_() {
    *WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8f9f_48f9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            __Cr_unique_ptr_8f9f_48f9f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test>,
                >(TestFactoryImpl::<
                    WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test,
                >::internal_new_fb19f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTest_RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
