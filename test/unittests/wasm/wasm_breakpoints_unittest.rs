// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-breakpoints-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::{Eq, check};
use crate::src::debug::debug_interface;
use crate::src::debug::debug::{Debug, StepAction};
use crate::src::debug::debug_interface::{DebugDelegate, ExceptionType, set_debug_delegate};
use crate::src::debug::interface_types::Location;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, WasmFrameSummary};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "testing")]
use crate::test_::common::flag_utils::FlagScope;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_macro_gen::to_byte_module_type_index;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest,
};
#[cfg(feature = "unittests")]
use crate::src::base::logging::cmp_ne_impl_tagged;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::wasm::wasm_breakpoints_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::wasm::wasm_breakpoints_unittest::{wasm_vec_f64, wasm_vec_i32, wasm_vec_isize};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function_6;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{make_unique, shared_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::Call_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{
    check_eq, check_eq_3, check_gt_3, cmp_eq_impl_4, cmp_eq_impl_5, cmp_eq_impl_i32_lhs, cmp_eq_impl_i32_usize,
    v8_fatal,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::bit_cast;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::{ConstVector, vector_of_array_ref};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::signature::FunctionSig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::debug::interface_types::BreakLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::execution::Execution;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::frames::{StackFrame, WasmFrame};
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::Factory;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory_base::FactoryBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::debug_objects::BreakPoint;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::String;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{ValueType, WASM_F32, WASM_F64, WASM_I32, WASM_I64};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_constants::VOID_CODE;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_debug::DebugInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmScript};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_F32_S_CONVERT_I32, EXPR_F64_CONST,
    EXPR_F64_DIV, EXPR_F64_S_CONVERT_I64, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_GE_U, EXPR_I32_SUB, EXPR_I64_CONST,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP, EXPR_NOP, EXPR_RETURN,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

#[cfg(feature = "unittests")]
pub unsafe fn translate_location(runner: *mut WasmRunnerBase, loc: *const Location) -> Location {
    // Convert locations from {func_index, offset_in_func} to
    // {0, offset_in_module}.
    let func_index = Location::get_line_number(loc);
    let func_offset =
        (*TestingModuleBuilder::get_function_at(WasmRunnerBase::builder(runner), func_index)).code.offset() as i32;
    let offset = Location::get_column_number(loc).wrapping_add(func_offset);
    {
        rt::local!(v = Location::construct_with_line_number(0, offset));
        *v
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn check_locations(
    runner: *mut WasmRunnerBase,
    native_module: *const NativeModule,
    start: Location,
    end: Location,
    expected_locations_init: initializer_list<Location>,
) {
    rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
    rt::scoped!(vector<Location, allocator<Location>>, expected_locations = vector::<Location, allocator<Location>>::new());
    for loc in rt::values(expected_locations_init.begin(), expected_locations_init.end()) {
        vector::<Location, allocator<Location>>::push_back_move(
            &raw mut expected_locations,
            translate_location(runner, &raw const loc),
        );
    }
    let success = WasmScript::get_possible_breakpoints(
        native_module,
        &translate_location(runner, &raw const start),
        &translate_location(runner, &raw const end),
        &raw mut locations,
    );
    check!(success, c"success");
    rt::printf(
        c"got %d locations: ".as_ptr(),
        rt::va!(vector::<BreakLocation, allocator<BreakLocation>>::size(&raw const locations) as i32),
    );
    let mut i: usize = 0;
    let e = vector::<BreakLocation, allocator<BreakLocation>>::size(&raw const locations);
    while i != e {
        rt::printf(
            c"%s<%d,%d>".as_ptr(),
            rt::va!(
                if i == 0 { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                Location::get_line_number(vector::<BreakLocation, allocator<BreakLocation>>::index_mut(
                    &raw mut locations,
                    i
                ) as *const Location),
                Location::get_column_number(vector::<BreakLocation, allocator<BreakLocation>>::index_mut(
                    &raw mut locations,
                    i
                ) as *const Location)
            ),
        );
        i = i.wrapping_add(1);
    }
    rt::printf(c"\n".as_ptr(), rt::va!());
    check_eq_3!(
        vector::<Location, allocator<Location>>::size(&raw const expected_locations),
        vector::<BreakLocation, allocator<BreakLocation>>::size(&raw const locations),
        c"expected_locations.size() == locations.size()"
    );
    let mut i: usize = 0;
    let e = vector::<BreakLocation, allocator<BreakLocation>>::size(&raw const locations);
    while i != e {
        check_eq!(
            Location::get_line_number(vector::<Location, allocator<Location>>::index_mut(
                &raw mut expected_locations,
                i
            )),
            Location::get_line_number(vector::<BreakLocation, allocator<BreakLocation>>::index_mut(
                &raw mut locations,
                i
            ) as *const Location),
            c"expected_locations[i].GetLineNumber() == locations[i].GetLineNumber()"
        );
        check_eq!(
            Location::get_column_number(vector::<Location, allocator<Location>>::index_mut(
                &raw mut expected_locations,
                i
            )),
            Location::get_column_number(vector::<BreakLocation, allocator<BreakLocation>>::index_mut(
                &raw mut locations,
                i
            ) as *const Location),
            c"expected_locations[i].GetColumnNumber() == locations[i].GetColumnNumber()"
        );
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn check_locations_fail(
    runner: *mut WasmRunnerBase,
    native_module: *const NativeModule,
    start: Location,
    end: Location,
) {
    rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
    let success = WasmScript::get_possible_breakpoints(
        native_module,
        &translate_location(runner, &raw const start),
        &translate_location(runner, &raw const end),
        &raw mut locations,
    );
    check!(!success, c"!success");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler {
    pub base: DebugDelegate,
    pub isolate: *mut Isolate,
    pub count: i32,
    pub expected_breaks: vector<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>,
}

#[cfg(feature = "unittests")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakHandlerAction {
    Continue = 3,
    StepOver = 1,
    StepInto,
    StepOut = 0,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandlerBreakPoint {
    pub position: i32,
    pub action: BreakHandlerAction,
    pub pre_action: function_6,
}

#[cfg(feature = "unittests")]
impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn construct(this: *mut Self, position: i32, action: BreakHandlerAction) {
        (*this).position = position;
        (*this).action = action;
        function_6::construct::<BreakPointClosure>(&raw mut (*this).pre_action, BreakPointClosure { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPointClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn new(position: i32, action: BreakHandlerAction, pre_action: *mut function_6) -> Self {
        Self { position, action, pre_action: function_6::new_copy(pre_action) }
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BreakHandlerBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandlerBreakPoint) { BreakHandlerBreakPoint::destroy(this) }
}

#[cfg(feature = "unittests")]
impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            position: (*other).position,
            action: (*other).action,
            pre_action: function_6::new_copy(&raw const (*other).pre_action),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { function_6::destroy(&raw mut (*this).pre_action); }
}

#[cfg(feature = "unittests")]
impl BreakHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        expected_breaks: initializer_list<BreakHandlerBreakPoint>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = rt::table!(BREAK_HANDLER_VTABLE);
        (*this).isolate = isolate;
        (*this).count = 0;
        (*this).expected_breaks = vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::from_initializer_list_initializer_list_2(expected_breaks);
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BREAK_HANDLER_VTABLE);
        // Check that all expected breakpoints have been hit.
        let _cmp = cmp_eq_impl_i32_usize(
            (*this).count,
            vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::size(
                &raw const (*this).expected_breaks,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"count_ == expected_breaks_.size()");
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, std::ptr::null_mut::<DebugDelegate>());
        vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::destroy_2(
            &raw mut (*this).expected_breaks,
        );
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const vector<i32, allocator<i32>>,
        break_reasons: BreakReasons,
    ) {
        rt::printf(c"Break #%d\n".as_ptr(), rt::va!((*this).count));
        check_gt_3!(
            vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::size(
                &raw const (*this).expected_breaks
            ),
            (*this).count,
            c"expected_breaks_.size() > count_"
        );
        // Check the current position.
        rt::local!(frame_it = DebuggableStackFrameIterator::construct((*this).isolate));
        let summ: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), DebuggableStackFrameIterator::frame(frame_it));
            *FrameSummary::as_wasm(t.live())
        };
        check_eq!(
            (*vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::index_mut(
                &raw mut (*this).expected_breaks,
                (*this).count as usize
            ))
            .position,
            WasmFrameSummary::code_offset(&raw const summ),
            c"expected_breaks_[count_].position == summ.code_offset()"
        );
        function_6::call(
            &raw const (*vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::index_mut(
                &raw mut (*this).expected_breaks,
                (*this).count as usize,
            ))
            .pre_action,
        );
        let next_action = (*vector::<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>::index_mut(
            &raw mut (*this).expected_breaks,
            (*this).count as usize,
        ))
        .action;
        match next_action {
            BreakHandlerAction::Continue => {}
            BreakHandlerAction::StepOver | BreakHandlerAction::StepInto | BreakHandlerAction::StepOut => {
                Debug::prepare_step(Isolate::debug((*this).isolate), StepAction::from_raw(next_action as i8));
            }
        }
        (*this).count = (*this).count.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandlerVtable {
    pub destroy: unsafe fn(*mut BreakHandler),
    pub delete: unsafe fn(*mut BreakHandler),
    pub script_compiled: unsafe fn(*mut BreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut BreakHandler, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut BreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut BreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut BreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut BreakHandler, usize, i32, bool, usize),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandler) { BreakHandler::destroy(this) }
}

#[cfg(feature = "unittests")]
pub static BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<BreakHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BreakHandlerVtable {
        destroy: BreakHandler::destroy,
        delete: |p0| unsafe {
            BreakHandler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        script_compiled: |p0, p1, p2| unsafe {
            DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            BreakHandler::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::exception_thrown(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_be_skipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::breakpoint_condition_evaluated(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

#[cfg(feature = "unittests")]
rt::forward!(BreakHandlerBreakPoint as NewWithZone<*const BreakHandlerBreakPoint, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(BreakHandlerBreakPoint as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
pub unsafe fn set_breakpoint(
    runner: *mut WasmRunnerBase,
    function_index: i32,
    byte_offset: i32,
    mut expected_set_byte_offset: i32,
) -> Handle<BreakPoint> {
    WasmRunnerBase::switch_to_debug(runner);
    let func_offset =
        (*TestingModuleBuilder::get_function_at(WasmRunnerBase::builder(runner), function_index)).code.offset() as i32;
    let mut code_offset = func_offset.wrapping_add(byte_offset);
    if expected_set_byte_offset == -1 {
        expected_set_byte_offset = byte_offset;
    }
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner));
    let script = DirectHandle::<Script>::with_object(
        WasmModuleObject::script(WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()),
        WasmRunnerBase::isolate(runner),
    );
    let break_point = Factory::new_break_point(
        Isolate::factory(WasmRunnerBase::isolate(runner)),
        {
            let v = *BREAK_INDEX.p();
            *BREAK_INDEX.p() = v.wrapping_add(1);
            v
        },
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(WasmRunnerBase::isolate(runner)) as *mut FactoryBase<Factory>,
        )),
    );
    check!(
        WasmScript::set_break_point(script, &raw mut code_offset, DirectHandle::<BreakPoint>::from_handle(break_point)),
        c"WasmScript::SetBreakPoint(script, &code_offset, break_point)"
    );
    break_point
}

pub static BREAK_INDEX: rt::Global<i32> = rt::Global::new(0);

#[cfg(feature = "unittests")]
pub unsafe fn clear_breakpoint(
    runner: *mut WasmRunnerBase,
    function_index: i32,
    byte_offset: i32,
    break_point: DirectHandle<BreakPoint>,
) {
    let func_offset =
        (*TestingModuleBuilder::get_function_at(WasmRunnerBase::builder(runner), function_index)).code.offset() as i32;
    let code_offset = func_offset.wrapping_add(byte_offset);
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner));
    let script = DirectHandle::<Script>::with_object(
        WasmModuleObject::script(WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()),
        WasmRunnerBase::isolate(runner),
    );
    check!(
        WasmScript::clear_break_point(script, code_offset, break_point),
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
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        WasmValue::eq(&raw const (*this).val, &raw const (*other).val)
    }
}

rt::forward!(WasmValWrapper as Eq<*const WasmValWrapper>: eq(this: *const Self, other: *const Self) -> bool = Self::eq);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandler {
    pub base: DebugDelegate,
    pub isolate: *mut Isolate,
    pub count: i32,
    pub expected_values: vector<BreakpointValues, allocator<BreakpointValues>>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakpointValues {
    pub locals: vector<WasmValue, allocator<WasmValue>>,
    pub stack: vector<WasmValue, allocator<WasmValue>>,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakpointValues) { BreakpointValues::destroy(this) }
}

#[cfg(feature = "unittests")]
impl BreakpointValues {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            locals: vector::<WasmValue, allocator<WasmValue>>::new_copy(&raw const (*other).locals),
            stack: vector::<WasmValue, allocator<WasmValue>>::new_copy(&raw const (*other).stack),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<WasmValue, allocator<WasmValue>>::destroy(&raw mut (*this).stack);
        vector::<WasmValue, allocator<WasmValue>>::destroy(&raw mut (*this).locals);
    }
}

#[cfg(feature = "unittests")]
impl CollectValuesBreakHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        expected_values: initializer_list<BreakpointValues>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = rt::table!(COLLECT_VALUES_BREAK_HANDLER_VTABLE);
        (*this).isolate = isolate;
        (*this).count = 0;
        (*this).expected_values =
            vector::<BreakpointValues, allocator<BreakpointValues>>::from_initializer_list_initializer_list_2(
                expected_values,
            );
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(COLLECT_VALUES_BREAK_HANDLER_VTABLE);
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, std::ptr::null_mut::<DebugDelegate>());
        vector::<BreakpointValues, allocator<BreakpointValues>>::destroy_2(&raw mut (*this).expected_values);
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const vector<i32, allocator<i32>>,
        break_reasons: BreakReasons,
    ) {
        rt::printf(c"Break #%d\n".as_ptr(), rt::va!((*this).count));
        check_gt_3!(
            vector::<BreakpointValues, allocator<BreakpointValues>>::size(&raw const (*this).expected_values),
            (*this).count,
            c"expected_values_.size() > count_"
        );
        let expected = vector::<BreakpointValues, allocator<BreakpointValues>>::index_mut(
            &raw mut (*this).expected_values,
            (*this).count as usize,
        );
        (*this).count = (*this).count.wrapping_add(1);
        let _handles = rt::scoped(HandleScope::new((*this).isolate));
        rt::local!(frame_it = DebuggableStackFrameIterator::construct((*this).isolate));
        let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(frame_it) as *mut StackFrame);
        let debug_info = NativeModule::get_debug_info(WasmFrame::native_module(frame));
        let num_locals =
            DebugInfo::get_num_locals(debug_info, StackFrame::pc(frame as *const StackFrame), (*this).isolate);
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            vector::<WasmValue, allocator<WasmValue>>::size(&raw const (*expected).locals),
            num_locals,
        );
        rt::check!(_cmp, v8_fatal, c"expected.locals.size() == num_locals");
        for i in 0..num_locals {
            let local_value = DebugInfo::get_local_value(
                debug_info,
                i,
                StackFrame::pc(frame as *const StackFrame),
                StackFrame::fp(frame as *const StackFrame),
                StackFrame::callee_fp(frame as *const StackFrame),
                (*this).isolate,
            );
            let _cmp = cmp_eq_impl_4::<WasmValWrapper, *const WasmValWrapper>(
                &WasmValWrapper {
                    val: *vector::<WasmValue, allocator<WasmValue>>::index_mut(&raw mut (*expected).locals, i as usize),
                },
                &WasmValWrapper { val: local_value },
            );
            rt::check!(_cmp, v8_fatal, c"WasmValWrapper{expected.locals[i]} == WasmValWrapper{local_value}");
        }
        let stack_depth =
            DebugInfo::get_stack_depth(debug_info, StackFrame::pc(frame as *const StackFrame), (*this).isolate);
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            vector::<WasmValue, allocator<WasmValue>>::size(&raw const (*expected).stack),
            stack_depth,
        );
        rt::check!(_cmp, v8_fatal, c"expected.stack.size() == stack_depth");
        for i in 0..stack_depth {
            let stack_value = DebugInfo::get_stack_value(
                debug_info,
                i,
                StackFrame::pc(frame as *const StackFrame),
                StackFrame::fp(frame as *const StackFrame),
                StackFrame::callee_fp(frame as *const StackFrame),
                (*this).isolate,
            );
            let _cmp = cmp_eq_impl_4::<WasmValWrapper, *const WasmValWrapper>(
                &WasmValWrapper {
                    val: *vector::<WasmValue, allocator<WasmValue>>::index_mut(&raw mut (*expected).stack, i as usize),
                },
                &WasmValWrapper { val: stack_value },
            );
            rt::check!(_cmp, v8_fatal, c"WasmValWrapper{expected.stack[i]} == WasmValWrapper{stack_value}");
        }
        Debug::prepare_step(Isolate::debug((*this).isolate), StepAction::StepInto);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandlerVtable {
    pub destroy: unsafe fn(*mut CollectValuesBreakHandler),
    pub delete: unsafe fn(*mut CollectValuesBreakHandler),
    pub script_compiled: unsafe fn(*mut CollectValuesBreakHandler, usize, bool),
    pub break_program_requested:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut CollectValuesBreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut CollectValuesBreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, bool, usize),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CollectValuesBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectValuesBreakHandler) { CollectValuesBreakHandler::destroy(this) }
}

#[cfg(feature = "unittests")]
pub static COLLECT_VALUES_BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<CollectValuesBreakHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectValuesBreakHandlerVtable {
            destroy: CollectValuesBreakHandler::destroy,
            delete: |p0| unsafe {
                CollectValuesBreakHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            script_compiled: |p0, p1, p2| unsafe {
                DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                CollectValuesBreakHandler::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            break_on_instrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
            },
            exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::exception_thrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    ExceptionType::from_raw(p5),
                )
            },
            is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            should_be_skipped: |p0, p1, p2, p3| unsafe {
                DebugDelegate::should_be_skipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            should_enter_function: |p0, p1, p2, p3| unsafe {
                DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::breakpoint_condition_evaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

#[cfg(feature = "unittests")]
rt::forward!(BreakpointValues as NewWithZone<*const BreakpointValues, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(BreakpointValues as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut WasmValue, v: T);
}

/// Special template to explicitly cast to WasmValue.
pub unsafe fn make_wasm_val<Arg: Copy>(arg: Arg) -> WasmValue
where
    WasmValue: Construct<Arg>,
{
    rt::local!(WasmValue, v = <WasmValue as Construct<Arg>>::construct(arg));
    *v
}

/// Translate long to i64 (ambiguous otherwise).
pub unsafe fn make_wasm_val_isize(arg: isize) -> WasmValue {
    // NOLINT: allow long parameter
    rt::local!(v = WasmValue::construct_from_isize(arg));
    *v
}

#[cfg(feature = "unittests")]
pub unsafe fn wasm_vec<Args0: Copy>(ret: *mut vector<WasmValue, allocator<WasmValue>>, args: Args0)
where
    WasmValue: Construct<Args0>,
{
    let mut arr = array::<WasmValue, 1> { __elems: [make_wasm_val::<Args0>(args)] };
    *ret = vector::<WasmValue, allocator<WasmValue>>::with_first_first::<__wrap_iter<*mut WasmValue>, *mut WasmValue>(
        array::<WasmValue, 1>::begin_mut(&raw mut arr),
        array::<WasmValue, 1>::end_mut(&raw mut arr),
    );
}

pub unsafe fn get_int_return_value(retval: MaybeDirectHandle<Object>) -> i32 {
    check!(!retval.is_null(), c"!retval.is_null()");
    let mut result: i32 = 0;
    check!(
        Object::to_int32_object(retval.to_handle_checked().deref_object(), &raw mut result),
        c"Object::ToInt32(*retval.ToHandleChecked(), &result)"
    );
    result
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_collect_possible_breakpoints(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
        ]),
    );
    let instance =
        TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner as *mut WasmRunnerBase)).deref();
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(WasmInstanceObject::module_object(instance.arrow()).arrow())
    );
    let _locations = rt::scoped(vector::<Location, allocator<Location>>::new());
    // Check all locations for function 0.
    {
        rt::local!(t, [Location; 5]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 0));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 10));
                *v
            },
            initializer_list::<Location>::of({
                Location::construct_with_line_number(t as *mut Location, 0, 1);
                Location::construct_with_line_number((t as *mut Location).add(1), 0, 2);
                Location::construct_with_line_number((t as *mut Location).add(2), 0, 4);
                Location::construct_with_line_number((t as *mut Location).add(3), 0, 6);
                Location::construct_with_line_number((t as *mut Location).add(4), 0, 7);
                t
            }),
        );
    }
    // Check a range ending at an instruction.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 2));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 4));
                *v
            },
            initializer_list::<Location>::of({
                Location::construct_with_line_number(&raw mut t as *mut Location, 0, 2);
                &raw mut t
            }),
        );
    }
    // Check a range ending one behind an instruction.
    {
        let mut t = rt::room!([Location; 2]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 2));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 5));
                *v
            },
            initializer_list::<Location>::of({
                Location::construct_with_line_number(&raw mut t as *mut Location, 0, 2);
                Location::construct_with_line_number((&raw mut t as *mut Location).add(1), 0, 4);
                &raw mut t
            }),
        );
    }
    // Check a range starting at an instruction.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 7));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 8));
                *v
            },
            initializer_list::<Location>::of({
                Location::construct_with_line_number(&raw mut t as *mut Location, 0, 7);
                &raw mut t
            }),
        );
    }
    // Check from an instruction to beginning of next function.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 7));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 10));
                *v
            },
            initializer_list::<Location>::of({
                Location::construct_with_line_number(&raw mut t as *mut Location, 0, 7);
                &raw mut t
            }),
        );
    }
    // Check from end of one function (no valid instruction position) to beginning
    // of next function. Must be empty, but not fail.
    check_locations(
        runner as *mut WasmRunnerBase,
        CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
        {
            rt::local!(v = Location::construct_with_line_number(0, 8));
            *v
        },
        {
            rt::local!(v = Location::construct_with_line_number(0, 10));
            *v
        },
        initializer_list::<Location>::new(),
    );
    // Check from one after the end of the function. Must fail.
    check_locations_fail(
        runner as *mut WasmRunnerBase,
        CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
        {
            rt::local!(v = Location::construct_with_line_number(0, 9));
            *v
        },
        {
            rt::local!(v = Location::construct_with_line_number(0, 10));
            *v
        },
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_collect_possible_breakpoints(test_execution_tier::LIFTOFF);
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmCollectPossibleBreakpoints".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 282)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 282), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 282), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_collect_possible_breakpoints_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_collect_possible_breakpoints(test_execution_tier::TURBOFAN);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_collect_possible_breakpoints_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmCollectPossibleBreakpoints".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 282)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 282), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 282), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_collect_possible_breakpoints_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_simple_break(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            11 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            3 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
        ]),
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        4,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 4, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_break(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_break_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_WasmSimpleBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                311,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest>,
                    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest,
                >(TestFactoryImpl::<
                    WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest,
                >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_break_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_break(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_break_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_WasmSimpleBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                311,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest>,
                    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest,
                >(TestFactoryImpl::<
                    WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest,
                >::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_break_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_non_breakable_position(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((1024i32 >> 7) & ((1 << 7) - 1)) as u8,
            EXPR_RETURN as u8,
        ]),
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 4, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(1024, get_int_return_value(retval), c"1024 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_non_breakable_position(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_non_breakable_position_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_WasmNonBreakablePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                329,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest>,
                        UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest,
                    >(TestFactoryImpl::<
                        WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest,
                    >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_non_breakable_position_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_non_breakable_position(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_non_breakable_position_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_WasmNonBreakablePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                329,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest>,
                        UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest,
                    >(TestFactoryImpl::<
                        WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest,
                    >::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_non_breakable_position_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_simple_stepping(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            11 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            3 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
        ]),
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first i32_const.
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    // i32_const
    // i32_const
    // I32Add
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 3]);
        let a = t.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 1, BreakHandlerAction::StepOver);
        BreakHandlerBreakPoint::construct(a.add(1), 3, BreakHandlerAction::StepOver);
        BreakHandlerBreakPoint::construct(a.add(2), 5, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_stepping(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_stepping_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmSimpleStepping".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 347)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 347), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 347), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_stepping_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_stepping(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_stepping_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmSimpleStepping".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 347)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 347), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 347), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_stepping_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_step_in_and_out(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner::<i32, i32>::construct(execution_tier));
    WasmRunnerBase::switch_to_debug(runner as *mut WasmRunnerBase);
    let f2 = WasmRunnerBase::new_function::<()>(runner as *mut WasmRunnerBase, std::ptr::null::<i8>());
    WasmFunctionCompiler::allocate_local(f2, WASM_I32.to_value_type());
    // Call f2 via indirect call, because a direct call requires f2 to exist when
    // we compile main, but we need to compile main first so that the order of
    // functions in the code section matches the function indexes.

    // return arg0
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_RETURN as u8]),
    );
    // for (int i = 0; i < 10; ++i) { f2(i); }
    WasmFunctionCompiler::build(
        f2,
        initializer_list::of(&[
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            10 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_GE_U as u8,
            EXPR_BR_IF as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_SUB as u8,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_CALL_FUNCTION as u8,
            WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as u8,
            EXPR_DROP as u8,
            EXPR_BR as u8,
            1,
            EXPR_END as u8,
        ]),
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmFunctionCompiler::function_index(f2),
    );
    // Set first breakpoint on the local_get (offset 19) before the Call.
    set_breakpoint(runner as *mut WasmRunnerBase, WasmFunctionCompiler::function_index(f2) as i32, 19, 19);
    // local_get
    // Call
    // in f2
    // After Call
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 4]);
        let a = t.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 19, BreakHandlerAction::StepInto);
        BreakHandlerBreakPoint::construct(a.add(1), 21, BreakHandlerAction::StepInto);
        BreakHandlerBreakPoint::construct(a.add(2), 1, BreakHandlerAction::StepOut);
        BreakHandlerBreakPoint::construct(a.add(3), 23, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    check!(
        !Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
            global,
            ConstVector::<DirectHandle<Object>>::new()
        )
        .base
        .is_null(),
        c"!Execution::Call(isolate, main_fun_wrapper, global, {}).is_null()"
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_step_in_and_out(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_step_in_and_out_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmStepInAndOut".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 371)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 371), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 371), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_step_in_and_out_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_step_in_and_out(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_step_in_and_out_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmStepInAndOut".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 371)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 371), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 371), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_step_in_and_out_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_get_locals_and_stack(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner::<(), i32>::construct(execution_tier));
    WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_I64.to_value_type());
    WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_F32.to_value_type());
    WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_F64.to_value_type());
    // set [1] to 17
    // set [2] to <arg0> = 7
    // set [3] to <arg1>/2 = 8.5
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I64_CONST as u8,
            17 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_SET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F32_S_CONVERT_I32 as u8,
            EXPR_LOCAL_SET as u8,
            2,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_F64_S_CONVERT_I64 as u8,
            EXPR_F64_CONST as u8,
            bit_cast::<f64, usize>(&2.0) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 8) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 16) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 24) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 32) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 40) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 48) as u8,
            (bit_cast::<f64, usize>(&2.0) >> 56) as u8,
            EXPR_F64_DIV as u8,
            EXPR_LOCAL_SET as u8,
            3,
        ]),
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first instruction (7 bytes for local decls: num
    // entries + 3x<count, type>).
    set_breakpoint(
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
        rt::temp!(t, [BreakpointValues; 11]);
        let a = t.p() as *mut BreakpointValues;
        wasm_vec_i32(&raw mut (*a).locals, 7, 0, 0.0, 0.0);
        wasm_breakpoints_unittest::wasm_vec(&raw mut (*a).stack);
        let v = a.add(1);
        wasm_vec_i32(&raw mut (*v).locals, 7, 0, 0.0, 0.0);
        wasm_vec_isize(&raw mut (*v).stack, 17);
        let v_2 = a.add(2);
        wasm_vec_i32(&raw mut (*v_2).locals, 7, 17, 0.0, 0.0);
        wasm_breakpoints_unittest::wasm_vec(&raw mut (*v_2).stack);
        let v_3 = a.add(3);
        wasm_vec_i32(&raw mut (*v_3).locals, 7, 17, 0.0, 0.0);
        wasm_vec::<i32>(&raw mut (*v_3).stack, 7);
        let v_4 = a.add(4);
        wasm_vec_i32(&raw mut (*v_4).locals, 7, 17, 0.0, 0.0);
        wasm_vec::<f32>(&raw mut (*v_4).stack, 7.0);
        let v_5 = a.add(5);
        wasm_vec_i32(&raw mut (*v_5).locals, 7, 17, 7.0, 0.0);
        wasm_breakpoints_unittest::wasm_vec(&raw mut (*v_5).stack);
        let v_6 = a.add(6);
        wasm_vec_i32(&raw mut (*v_6).locals, 7, 17, 7.0, 0.0);
        wasm_vec_isize(&raw mut (*v_6).stack, 17);
        let v_7 = a.add(7);
        wasm_vec_i32(&raw mut (*v_7).locals, 7, 17, 7.0, 0.0);
        wasm_vec::<f64>(&raw mut (*v_7).stack, 17.0);
        let v_8 = a.add(8);
        wasm_vec_i32(&raw mut (*v_8).locals, 7, 17, 7.0, 0.0);
        wasm_vec_f64(&raw mut (*v_8).stack, 17.0, 2.0);
        let v_9 = a.add(9);
        wasm_vec_i32(&raw mut (*v_9).locals, 7, 17, 7.0, 0.0);
        wasm_vec::<f64>(&raw mut (*v_9).stack, 8.5);
        let v_10 = a.add(10);
        wasm_vec_i32(&raw mut (*v_10).locals, 7, 17, 7.0, 8.5);
        wasm_breakpoints_unittest::wasm_vec(&raw mut (*v_10).stack);
        CollectValuesBreakHandler::construct(
            break_handler,
            isolate,
            initializer_list::<BreakpointValues>::of(t.live()),
        );
    }
    let _break_handler = rt::guard(break_handler);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let mut args: [DirectHandle<Object>; 1] =
        [DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(7),
            isolate,
        ))];
    check!(
        !Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
            global,
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector()
        )
        .base
        .is_null(),
        c"!Execution::Call(isolate, main_fun_wrapper, global, base::VectorOf(args)) .is_null()"
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_get_locals_and_stack(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_get_locals_and_stack_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmGetLocalsAndStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 410)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 410), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 410), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_get_locals_and_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_get_locals_and_stack(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_get_locals_and_stack_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmGetLocalsAndStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 410)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 410), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 410), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_get_locals_and_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_remove_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            14 & (1u8 << 7).wrapping_sub(1),
        ]),
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut to_delete = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        4,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 3]);
        let a = t_2.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 1, BreakHandlerAction::Continue);
        function_6::construct::<RunWasmWasmRemoveBreakPointClosure>(
            t.p(),
            RunWasmWasmRemoveBreakPointClosure { runner, to_delete: &raw mut to_delete },
        );
        *a.add(1) = BreakHandlerBreakPoint::new(2, BreakHandlerAction::Continue, t.live());
        BreakHandlerBreakPoint::construct(a.add(2), 4, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t_2.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_break_point(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmRemoveBreakPoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 457)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 457), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 457), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_break_point_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_break_point(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmRemoveBreakPoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 457)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 457), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 457), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_break_point_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWasmRemoveBreakPointClosure {
    pub runner: *mut WasmRunner0<i32>,
    pub to_delete: *mut Handle<BreakPoint>,
}

#[cfg(feature = "unittests")]
impl RunWasmWasmRemoveBreakPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::from_handle(*(*this).to_delete),
        );
    }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
rt::forward!(RunWasmWasmRemoveBreakPointClosure as Call_2: call(this: *const Self) = Self::call);

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_remove_last_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            14 & (1u8 << 7).wrapping_sub(1),
        ]),
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut to_delete = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 2]);
        let a = t_2.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 1, BreakHandlerAction::Continue);
        function_6::construct::<RunWasmWasmRemoveLastBreakPointClosure>(
            t.p(),
            RunWasmWasmRemoveLastBreakPointClosure { runner, to_delete: &raw mut to_delete },
        );
        *a.add(1) = BreakHandlerBreakPoint::new(2, BreakHandlerAction::Continue, t.live());
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t_2.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_last_break_point(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_last_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_WasmRemoveLastBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                488,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest>,
                        UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest,
                    >(TestFactoryImpl::<
                        WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest,
                    >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_last_break_point_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_last_break_point(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_last_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmRemoveLastBreakPoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 488)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 488), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 488), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_last_break_point_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWasmRemoveLastBreakPointClosure {
    pub runner: *mut WasmRunner0<i32>,
    pub to_delete: *mut Handle<BreakPoint>,
}

#[cfg(feature = "unittests")]
impl RunWasmWasmRemoveLastBreakPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::from_handle(*(*this).to_delete),
        );
    }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
rt::forward!(RunWasmWasmRemoveLastBreakPointClosure as Call_2: call(this: *const Self) = Self::call);

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_remove_all_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            14 & (1u8 << 7).wrapping_sub(1),
        ]),
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    let mut bp1 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    let mut bp2 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut bp3 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 1]);
        function_6::construct::<RunWasmWasmRemoveAllBreakPointClosure>(
            t.p(),
            RunWasmWasmRemoveAllBreakPointClosure { runner, bp1: &raw mut bp1, bp2: &raw mut bp2, bp3: &raw mut bp3 },
        );
        *t_2.p() = [BreakHandlerBreakPoint::new(1, BreakHandlerAction::Continue, t.live())];
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t_2.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_all_break_point(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_all_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_WasmRemoveAllBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                516,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest>,
                        UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest,
                    >(TestFactoryImpl::<
                        WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest,
                    >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_all_break_point_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_all_break_point(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_all_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_WasmRemoveAllBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                516,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest>,
                        UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest,
                    >(TestFactoryImpl::<
                        WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest,
                    >::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_all_break_point_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWasmRemoveAllBreakPointClosure {
    pub runner: *mut WasmRunner0<i32>,
    pub bp1: *mut Handle<BreakPoint>,
    pub bp2: *mut Handle<BreakPoint>,
    pub bp3: *mut Handle<BreakPoint>,
}

#[cfg(feature = "unittests")]
impl RunWasmWasmRemoveAllBreakPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            1,
            DirectHandle::<BreakPoint>::from_handle(*(*this).bp1),
        );
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::from_handle(*(*this).bp3),
        );
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            2,
            DirectHandle::<BreakPoint>::from_handle(*(*this).bp2),
        );
    }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
rt::forward!(RunWasmWasmRemoveAllBreakPointClosure as Call_2: call(this: *const Self) = Self::call);

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_break_in_post_mvp(execution_tier: TestExecutionTier) {
    // This test checks that we don't fail if experimental / post-MVP opcodes are
    // being used. There was a bug where we were trying to update the "detected"
    // features set, but we were passing a nullptr when compiling with
    // breakpoints.
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    // [] -> [i32, i32]
    let mut sig_types: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
    let sig = FunctionSig::new(2, 0, &raw mut sig_types as *const ValueType);
    let sig_idx =
        TestingModuleBuilder::add_signature(WasmRunnerBase::builder(runner as *mut WasmRunnerBase), &raw const sig);
    let return_: i32 = 13;
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            to_byte_module_type_index(sig_idx),
            EXPR_I32_CONST as u8,
            13 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            23 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
            EXPR_DROP as u8,
        ]),
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 3, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(return_, get_int_return_value(retval), c"kReturn == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_break_in_post_mvp(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_break_in_post_mvp_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmBreakInPostMVP".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 546)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 546), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 546), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_break_in_post_mvp_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_break_in_post_mvp(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_break_in_post_mvp_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmBreakInPostMVP".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 546)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 546), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 546), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_break_in_post_mvp_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_regress10889(execution_tier: TestExecutionTier) {
    rt::object!(scope_print_wasm_code = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).print_wasm_code, true));
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress10889(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_regress10889_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_Regress10889".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 578)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 578), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 578), UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffRegress10889Test>, UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffRegress10889Test>::new_wasm_breakpoints_test_run_wasm_liftoff_regress10889_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress10889(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_regress10889_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_Regress10889".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 578)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 578), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 578), UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanRegress10889Test>, UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanRegress10889Test>::new_wasm_breakpoints_test_run_wasm_turbofan_regress10889_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub setup: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffRegress10889Test::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffRegress10889Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffRegress10889Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub setup: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanRegress10889Test::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanRegress10889Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanRegress10889Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_breakpoint_multiple_scripts(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            11 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            3 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
        ]),
    );
    WasmRunnerBase::switch_to_debug(runner as *mut WasmRunnerBase);
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner as *mut WasmRunnerBase));
    let module_object = DirectHandle::<WasmModuleObject>::with_object(
        WasmInstanceObject::module_object(instance.arrow().arrow().arrow()),
        isolate,
    );
    let script1 =
        DirectHandle::<Script>::with_object(WasmModuleObject::script(module_object.arrow().arrow().arrow()), isolate);
    rt::scoped!(
        shared_ptr<NativeModule>,
        native_module = CppGCManaged::<NativeModule>::get::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(
            WasmModuleObject::managed_native_module(module_object.arrow().arrow().arrow()).arrow()
        )
    );
    let script2 = WasmEngine::get_or_create_script(
        get_wasm_engine(),
        isolate,
        &raw const native_module,
        string_view::of(c"custom://other-url.wasm"),
    );
    let _cmp = cmp_ne_impl_tagged::<Script>(script1.deref(), script2.deref());
    rt::check!(_cmp, v8_fatal, c"*script1 != *script2");
    let func_offset = (*TestingModuleBuilder::get_function_at(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
    ))
    .code
    .offset() as i32;
    let mut code_offset = func_offset.wrapping_add(1);
    let bp1 = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
        Isolate::factory(isolate),
        1,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    ));
    let bp2 = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
        Isolate::factory(isolate),
        2,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    ));
    let bp3 = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
        Isolate::factory(isolate),
        3,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    ));
    // Set two breakpoints at the same offset on script1, and one on script2.
    check!(
        WasmScript::set_break_point(script1, &raw mut code_offset, bp1),
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp1)"
    );
    check!(
        WasmScript::set_break_point(script1, &raw mut code_offset, bp2),
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp2)"
    );
    check!(
        WasmScript::set_break_point(script2, &raw mut code_offset, bp3),
        c"WasmScript::SetBreakPoint(script2, &code_offset, bp3)"
    );
    // Clearing bp1 (on script1) and bp3 (on script2) must leave bp2 active on
    // script1.
    check!(
        WasmScript::clear_break_point(script1, code_offset, bp1),
        c"WasmScript::ClearBreakPoint(script1, code_offset, bp1)"
    );
    check!(
        WasmScript::clear_break_point(script2, code_offset, bp3),
        c"WasmScript::ClearBreakPoint(script2, code_offset, bp3)"
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 1, BreakHandlerAction::Continue);
        BreakHandler::construct(count_breaks, isolate, initializer_list::<BreakHandlerBreakPoint>::of(t.live()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let mut retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
    // Clearing the last remaining breakpoint (bp2 on script1) must remove it
    // from DebugInfo, and clearing again must return false.
    check!(
        WasmScript::clear_break_point(script1, code_offset, bp2),
        c"WasmScript::ClearBreakPoint(script1, code_offset, bp2)"
    );
    check!(
        !WasmScript::clear_break_point(script1, code_offset, bp2),
        c"!WasmScript::ClearBreakPoint(script1, code_offset, bp2)"
    );
    retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_breakpoint_multiple_scripts(test_execution_tier::LIFTOFF);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_breakpoint_multiple_scripts_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmBreakpointMultipleScripts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 585)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 585), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 585), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_breakpoint_multiple_scripts_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_breakpoint_multiple_scripts(test_execution_tier::TURBOFAN);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_breakpoint_multiple_scripts_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmBreakpointMultipleScripts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 585)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 585), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 585), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_breakpoint_multiple_scripts_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandler {
    pub base: DebugDelegate,
    pub isolate: *mut Isolate,
    pub skipped_offset: i32,
    pub hit_offsets: *mut vector<i32, allocator<i32>>,
    pub hit_breakpoint_ids: *mut vector<i32, allocator<i32>>,
}

impl SkipListBreakHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        skipped_offset: i32,
        hit_offsets: *mut vector<i32, allocator<i32>>,
        hit_breakpoint_ids: *mut vector<i32, allocator<i32>>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = rt::table!(SKIP_LIST_BREAK_HANDLER_VTABLE);
        (*this).isolate = isolate;
        (*this).skipped_offset = skipped_offset;
        (*this).hit_offsets = hit_offsets;
        (*this).hit_breakpoint_ids = hit_breakpoint_ids;
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SKIP_LIST_BREAK_HANDLER_VTABLE);
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, std::ptr::null_mut::<DebugDelegate>());
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn should_be_skipped(
        this: *mut Self,
        script: Local<debug_interface::Script>,
        line: i32,
        column: i32,
    ) -> bool {
        line == 0 && column == (*this).skipped_offset
    }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        inspector_break_points_hit: *const vector<i32, allocator<i32>>,
        break_reasons: BreakReasons,
    ) {
        rt::local!(frame_it = DebuggableStackFrameIterator::construct((*this).isolate));
        let summ: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), DebuggableStackFrameIterator::frame(frame_it));
            *FrameSummary::as_wasm(t.live())
        };
        vector::<i32, allocator<i32>>::push_back_move(
            (*this).hit_offsets,
            WasmFrameSummary::code_offset(&raw const summ),
        );
        for id in rt::values(
            vector::<i32, allocator<i32>>::begin(inspector_break_points_hit).__i,
            vector::<i32, allocator<i32>>::end(inspector_break_points_hit).__i,
        ) {
            vector::<i32, allocator<i32>>::push_back_copy((*this).hit_breakpoint_ids, id);
        }
        if vector::<i32, allocator<i32>>::size((*this).hit_offsets) == 1 {
            Debug::prepare_step(Isolate::debug((*this).isolate), StepAction::StepOver);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandlerVtable {
    pub destroy: unsafe fn(*mut SkipListBreakHandler),
    pub delete: unsafe fn(*mut SkipListBreakHandler),
    pub script_compiled: unsafe fn(*mut SkipListBreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut SkipListBreakHandler, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut SkipListBreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut SkipListBreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut SkipListBreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut SkipListBreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for SkipListBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SkipListBreakHandler) { SkipListBreakHandler::destroy(this) }
}

pub static SKIP_LIST_BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<SkipListBreakHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SkipListBreakHandlerVtable {
            destroy: SkipListBreakHandler::destroy,
            delete: |p0| unsafe {
                SkipListBreakHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            script_compiled: |p0, p1, p2| unsafe {
                DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                SkipListBreakHandler::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            break_on_instrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
            },
            exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::exception_thrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    ExceptionType::from_raw(p5),
                )
            },
            is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            should_be_skipped: |p0, p1, p2, p3| unsafe {
                SkipListBreakHandler::should_be_skipped(p0, rt::same_bytes(p1), p2, p3)
            },
            should_enter_function: |p0, p1, p2, p3| unsafe {
                DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::breakpoint_condition_evaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            11 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            3 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
        ]),
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first i32_const (offset 1) and second i32_const
    // (offset 3).
    let bp1 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    let bp2 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    let func_offset = (*TestingModuleBuilder::get_function_at(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
    ))
    .code
    .offset() as i32;
    let skipped_module_offset = func_offset.wrapping_add(3);
    rt::scoped!(vector<i32, allocator<i32>>, hit_offsets = vector::<i32, allocator<i32>>::new());
    rt::scoped!(vector<i32, allocator<i32>>, hit_breakpoint_ids = vector::<i32, allocator<i32>>::new());
    rt::object!(
        handler = SkipListBreakHandler::construct(
            isolate,
            skipped_module_offset,
            &raw mut hit_offsets,
            &raw mut hit_breakpoint_ids
        )
    );
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
    // Stepping from offset 1 with offset 3 in the skip list must still pause at
    // the user breakpoint at offset 3 and report both breakpoints as hit.
    rt::scoped!(vector<i32, allocator<i32>>, expected_offsets = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::<i32>::of(&[1, 3])));
    rt::scoped!(vector<i32, allocator<i32>>, expected_bp_ids = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::of(&[BreakPoint::id(bp1.arrow().arrow()), BreakPoint::id(bp2.arrow().arrow())])));
    let _cmp = cmp_eq_impl_5::<*const vector<i32, allocator<i32>>, i32, allocator<i32>>(
        &raw const expected_offsets,
        &raw const hit_offsets,
    );
    rt::check!(_cmp, v8_fatal, c"expected_offsets == hit_offsets");
    let _cmp = cmp_eq_impl_5::<*const vector<i32, allocator<i32>>, i32, allocator<i32>>(
        &raw const expected_bp_ids,
        &raw const hit_breakpoint_ids,
    );
    rt::check!(_cmp, v8_fatal, c"expected_bp_ids == hit_breakpoint_ids");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(test_execution_tier::LIFTOFF);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_stepping_with_skip_list_hits_breakpoint_test_test_info()
{
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 685)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 685), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 685), UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest>, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_stepping_with_skip_list_hits_breakpoint_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(test_execution_tier::TURBOFAN);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_stepping_with_skip_list_hits_breakpoint_test_test_info()
 {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 685)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 685), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(), 685), UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_stepping_with_skip_list_hits_breakpoint_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
