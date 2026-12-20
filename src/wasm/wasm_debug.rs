// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2019 the V8 project authors. All rights reserved.  Use of
// this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-debug.cc, src/wasm/wasm-debug.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::binary_search::{
    binary_search___wrap_iter_const_i32_ptr_i32, binary_search___wrap_iter_i32_ptr_i32, binary_search_const_i32_ptr_i32,
};
use crate::lib::__algorithm::lower_bound::{lower_bound_6232, lower_bound___wrap_iter_i32_ptr_i32, lower_bound_b631};
use crate::lib::__algorithm::sort::sort___wrap_iter_i32_ptr;
use crate::lib::__algorithm::unique::unique___wrap_iter_i32_ptr;
use crate::lib::__functional::hash::{__Cr_hash_1c9ed, __Cr_hash_27b25};
use crate::lib::__hash_table::{
    __hash_const_iterator, __hash_iterator, __hash_node_5bed, __hash_node_a6ad, __hash_node_ebb4,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_DebugInfoImpl, unique_ptr_DebugSideTable,
};
use crate::lib::__tree::__Cr___tree_node_51565;
use crate::lib::__utility::pair::__Cr_get_T_604_94f2d;
use crate::lib::__vector::vector::{
    __Cr_vector_BreakLocation_10815, __Cr_vector_Entry_37bb5, __Cr_vector_Value_ee7f6, vector_CachedDebuggingCode,
    vector_WasmFunction, vector_i32,
};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::set::set_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_9650,
    unordered_map_Isolate_ptr_PerIsolateDebugData, unordered_map_i32_vector_i32,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::memory::{Memory, ReadUnalignedValue_array_i8_16, base_ReadUnalignedValue_usize_28_77a81};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::{SmallVector_i32_4, base_kInlineSize_b0ac7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79, op_eq_173};
use crate::src::base::vector::{
    base_ArrayVector_T_243_66e3b, base_VectorOf_T_256_0bc23, base_VectorOf_T_256_c0fd9,
    base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b,
};
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{AllocationHint, NO_ID, StackFrameId, allocation_type, kMaxInt};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::__algorithm::iter_swap::iter_swap_0cf2;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_DebugInfoImpl_0;
use crate::src::debug::debug::{Debug, StepInto, StepNone};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::interface_types::{Location, kCommonBreakLocation};
use crate::src::execution::frames::{
    CommonFrame, FrameSummary, FrameSummary_WasmFrameSummary, StackFrame, StackFrameIterator, StackFrameIteratorBase,
    WasmFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::x64::frame_constants_x64::WasmDebugBreakFrameConstants;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::{BreakPoint, BreakPointInfo};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, WeakArrayList, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::IsFixedArray;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::script::Script;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::baseline::liftoff_bailout_reasons::LiftoffBailoutReasonToString;
use crate::src::wasm::baseline::liftoff_compiler::{
    ExecuteLiftoffCompilation, GenerateLiftoffDebugSideTable, LiftoffOptions, location_kind_for_deopt,
};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder::{BodyLocalDecls, BytecodeIterator, FunctionBody};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::std_object_sizes::{ContentSize, ContentSize_46};
use crate::src::wasm::value_type::{
    ValueType, ValueTypeBase, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid,
    kWasmF32, kWasmF64, kWasmI32, kWasmI64, kWasmS128,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::kOSRTargetOffset;
use crate::src::wasm::wasm_engine::{GetWasmCodeManager, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_module::{GetContainingWasmFunction, GetNearestWasmFunction, WasmFunction, WasmModule};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmScript, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{WasmOpcodes, kExprReturn};
use crate::src::wasm::wasm_subtyping::EquivalentTypes_WasmModule_ptr;
use crate::src::wasm::wasm_tier::{ForDebugging, kForStepping, kWithBreakpoints};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;

pub type ReturnLocation = u32;
pub const kAfterBreakpoint: ReturnLocation = 0;
pub const kAfterWasmCall: ReturnLocation = 1;

pub unsafe fn FindNewPC(
    frame: *mut WasmFrame,
    wasm_code: *mut WasmCode,
    byte_offset: i32,
    return_location: ReturnLocation,
) -> usize {
    let new_pos_table = WasmCode::source_positions(wasm_code);
    // Find the size of the call instruction by computing the distance from the
    // source position entry to the return address.
    let old_code: *mut WasmCode = WasmFrame::wasm_code(frame);
    let pc_offset =
        StackFrame::pc(frame as *const StackFrame).wrapping_sub(WasmCode::instruction_start(old_code)) as i32;
    let old_pos_table = WasmCode::source_positions(old_code);
    let mut call_offset: i32 = -1;
    rt::local!(old_it, SourcePositionTableIterator);
    SourcePositionTableIterator::ctor(
        old_it,
        old_pos_table,
        SourcePositionTableIterator::kJavaScriptOnly,
        SourcePositionTableIterator::kSkipFunctionEntry,
    );
    while !SourcePositionTableIterator::done(old_it) && SourcePositionTableIterator::code_offset(old_it) < pc_offset {
        call_offset = SourcePositionTableIterator::code_offset(old_it);
        SourcePositionTableIterator::Advance(old_it);
    }
    let call_instruction_size = pc_offset.wrapping_sub(call_offset);
    // If {return_location == kAfterBreakpoint}, we want to skip the breakpoint
    // preamble/handler and resume at the first instruction representing the Wasm
    // statement. Thus, we find the first code offset marked as a statement.
    if return_location == kAfterBreakpoint {
        rt::local!(it, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor(
            it,
            new_pos_table,
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        loop {
            rt::check!(!SourcePositionTableIterator::done(it), V8_Fatal, c"!it.done()");
            if SourcePositionTableIterator::source_position(it).ScriptOffset() == byte_offset {
                break;
            }
            SourcePositionTableIterator::Advance(it);
        }
        while !SourcePositionTableIterator::is_statement(it) {
            SourcePositionTableIterator::Advance(it);
            rt::check!(!SourcePositionTableIterator::done(it), V8_Fatal, c"!it.done()");
        }
        return WasmCode::instruction_start(wasm_code)
            .wrapping_add(SourcePositionTableIterator::code_offset(it) as usize)
            .wrapping_add(call_instruction_size as usize);
    }
    // If {return_location == kAfterWasmCall}, the frame is waiting for a call or
    // trap to return. Multiple calls or Out-Of-Line (OOL) traps can be emitted
    // for the same bytecode offset. Because the only source position difference
    // between {old_code} and {new_code} is whether a breakpoint is emitted at the
    // start of each instruction (before any calls or OOL traps for that
    // instruction), the number of matching entries *after* {call_offset} is
    // identical in both tables.
    let mut remaining_matches: usize = 0;
    while !SourcePositionTableIterator::done(old_it) {
        if SourcePositionTableIterator::source_position(old_it).ScriptOffset() == byte_offset {
            remaining_matches = remaining_matches.wrapping_add(1);
        }
        SourcePositionTableIterator::Advance(old_it);
    }
    rt::local!(matching_offsets, SmallVector_i32_4);
    SmallVector_i32_4::ctor::<{ base_kInlineSize_b0ac7 }>(matching_offsets);
    let _matching_offsets = rt::guard(matching_offsets);
    {
        rt::local!(it, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor(
            it,
            new_pos_table,
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        while !SourcePositionTableIterator::done(it) {
            if SourcePositionTableIterator::source_position(it).ScriptOffset() == byte_offset {
                SmallVector_i32_4::push_back(matching_offsets, SourcePositionTableIterator::code_offset(it));
            }
            SourcePositionTableIterator::Advance(it);
        }
    }
    let _cmp = CmpLTImpl_usize_usize(remaining_matches, SmallVector_i32_4::size(matching_offsets));
    rt::check!(_cmp, V8_Fatal, c"remaining_matches < matching_offsets.size()");
    let code_offset = *SmallVector_i32_4::op_index(
        matching_offsets,
        SmallVector_i32_4::size(matching_offsets).wrapping_sub(1).wrapping_sub(remaining_matches),
    );
    WasmCode::instruction_start(wasm_code)
        .wrapping_add(code_offset as usize)
        .wrapping_add(call_instruction_size as usize)
}

impl DebugSideTable {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"Debug side table (".as_ptr()),
                        (*this).num_locals_,
                    ),
                    c" locals, ".as_ptr(),
                ),
                __Cr_vector_Entry_37bb5::size(&raw const (*this).entries_),
            ),
            c" entries):\n".as_ptr(),
        );
        for entry in rt::each(
            __Cr_vector_Entry_37bb5::begin_const(&raw const (*this).entries_).__i_,
            __Cr_vector_Entry_37bb5::end_const(&raw const (*this).entries_).__i_,
        ) {
            DebugSideTable_Entry::Print(entry, os);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    }
}

impl DebugSideTable_Entry {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_i32(
                            ostream::__Cr_op_shl_fn_912af(op_shl_i8_char_traits_i8(os, setw(6)), Some(hex)),
                            (*this).pc_offset_,
                        ),
                        Some(dec),
                    ),
                    c" stack height ".as_ptr(),
                ),
                (*this).stack_height_,
            ),
            c" [".as_ptr(),
        );
        for value in rt::each(
            __Cr_vector_Value_ee7f6::begin_const(&raw const (*this).changed_values_).__i_,
            __Cr_vector_Value_ee7f6::end_const(&raw const (*this).changed_values_).__i_,
        ) {
            {
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()), {
                        ValueTypeBase::name(t_1.p(), &raw const (*value).type_.base);
                        t_1.live()
                    }),
                    c":".as_ptr(),
                );
            }
            match (*value).storage {
                Self::kConstant => {
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"const#".as_ptr()), (*value).i32_const);
                }
                Self::kRegister => {
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"reg#".as_ptr()), *(*value).reg_code());
                }
                Self::kStack => {
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"stack#".as_ptr()), *(*value).stack_offset());
                }
                _ => {}
            }
        }
        op_shl_char_traits_i8_i8_ptr(os, c" ]\n".as_ptr());
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        ContentSize::<DebugSideTable_Entry_Value>(&raw const (*this).changed_values_)
    }
}

impl DebugSideTable {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize =
            size_of::<Self>().wrapping_add(ContentSize::<DebugSideTable_Entry>(&raw const (*this).entries_));
        for entry in rt::each(
            __Cr_vector_Entry_37bb5::begin_const(&raw const (*this).entries_).__i_,
            __Cr_vector_Entry_37bb5::end_const(&raw const (*this).entries_).__i_,
        ) {
            result = result.wrapping_add(DebugSideTable_Entry::EstimateCurrentMemoryConsumption(entry));
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl {
    pub native_module_: *mut NativeModule,
    pub debug_side_tables_mutex_: Mutex,
    /// DebugSideTable per code object, lazily initialized.
    pub debug_side_tables_: unordered_map_9650,
    /// {mutex_} protects all fields below.
    pub mutex_: Mutex,
    pub cached_debugging_code_: vector_CachedDebuggingCode,
    /// Isolate-specific data.
    pub per_isolate_data_: unordered_map_Isolate_ptr_PerIsolateDebugData,
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_dtor_373e5(&raw mut (*this).per_isolate_data_);
        vector_CachedDebuggingCode::__Cr_dtor_9d8a8(&raw mut (*this).cached_debugging_code_);
        Mutex::dtor(&raw mut (*this).mutex_);
        unordered_map_9650::__Cr_dtor_fb24f(&raw mut (*this).debug_side_tables_);
        Mutex::dtor(&raw mut (*this).debug_side_tables_mutex_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, native_module: *mut NativeModule) {
        (*this).native_module_ = native_module;
        Mutex::ctor(&raw mut (*this).debug_side_tables_mutex_);
        (*this).debug_side_tables_ = unordered_map_9650::new();
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).cached_debugging_code_ = vector_CachedDebuggingCode::new();
        (*this).per_isolate_data_ = unordered_map_Isolate_ptr_PerIsolateDebugData::new();
    }

    #[inline]
    pub unsafe fn GetNumLocals(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        rt::local!(scope, DebugInfoImpl_FrameInspectionScope);
        DebugInfoImpl_FrameInspectionScope::ctor(scope, this, pc, isolate);
        let _scope = rt::guard(scope);
        if !DebugInfoImpl_FrameInspectionScope::is_inspectable(scope) {
            return 0;
        }
        DebugSideTable::num_locals((*scope).debug_side_table)
    }

    #[inline]
    pub unsafe fn GetLocalValue(
        this: *mut Self,
        local: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        rt::local!(scope, DebugInfoImpl_FrameInspectionScope);
        DebugInfoImpl_FrameInspectionScope::ctor(scope, this, pc, isolate);
        let _scope = rt::guard(scope);
        Self::GetValue(
            this,
            (*scope).debug_side_table,
            (*scope).debug_side_table_entry,
            local,
            fp,
            debug_break_fp,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetStackDepth(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        rt::local!(scope, DebugInfoImpl_FrameInspectionScope);
        DebugInfoImpl_FrameInspectionScope::ctor(scope, this, pc, isolate);
        let _scope = rt::guard(scope);
        if !DebugInfoImpl_FrameInspectionScope::is_inspectable(scope) {
            return 0;
        }
        let num_locals = DebugSideTable::num_locals((*scope).debug_side_table);
        let stack_height = DebugSideTable_Entry::stack_height((*scope).debug_side_table_entry);
        stack_height.wrapping_sub(num_locals)
    }

    #[inline]
    pub unsafe fn GetStackValue(
        this: *mut Self,
        index: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        rt::local!(scope, DebugInfoImpl_FrameInspectionScope);
        DebugInfoImpl_FrameInspectionScope::ctor(scope, this, pc, isolate);
        let _scope = rt::guard(scope);
        let num_locals = DebugSideTable::num_locals((*scope).debug_side_table);
        let value_count = DebugSideTable_Entry::stack_height((*scope).debug_side_table_entry);
        if num_locals.wrapping_add(index) >= value_count {
            return WasmValue::new();
        }
        Self::GetValue(
            this,
            (*scope).debug_side_table,
            (*scope).debug_side_table_entry,
            num_locals.wrapping_add(index),
            fp,
            debug_break_fp,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetFunctionAtAddress(this: *mut Self, pc: usize, isolate: *mut Isolate) -> *const WasmFunction {
        rt::local!(scope, DebugInfoImpl_FrameInspectionScope);
        DebugInfoImpl_FrameInspectionScope::ctor(scope, this, pc, isolate);
        let _scope = rt::guard(scope);
        let module = NativeModule::module((*this).native_module_);
        vector_WasmFunction::op_index_const(&raw const (*module).functions, WasmCode::index((*scope).code) as usize)
    }

    /// If the frame position is not in the list of breakpoints, return that
    /// position. Return 0 otherwise.
    /// This is used to generate a "dead breakpoint" in Liftoff, which is necessary
    /// for OSR to find the correct return address.
    #[inline]
    pub unsafe fn DeadBreakpoint(this: *mut Self, frame: *mut WasmFrame, breakpoints: base_Vector_d161b<i32>) -> i32 {
        let summary: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            *FrameSummary::AsWasm(t_1.live())
        };
        let func_index = FrameSummary_WasmFrameSummary::function_index(&raw const summary) as i32;
        let function = vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module((*this).native_module_)).functions,
            func_index as usize,
        );
        let offset = FrameSummary_WasmFrameSummary::SourcePosition(&raw const summary)
            .wrapping_sub((*function).code.offset() as i32);
        if binary_search_const_i32_ptr_i32(breakpoints.begin(), breakpoints.end(), &raw const offset) {
            return 0;
        }
        offset
    }

    /// Find the dead breakpoints (see above) for all Wasm frames of the given
    /// function that are currently paused at a breakpoint.
    #[inline]
    pub unsafe fn DeadBreakpoints(
        ret: *mut vector_i32,
        this: *mut Self,
        func_index: i32,
        breakpoints: base_Vector_d161b<i32>,
        isolate: *mut Isolate,
    ) {
        let isolate_it = unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_find_T_b8631(
            &raw mut (*this).per_isolate_data_,
            &raw const isolate,
        );
        let stepping_frame: StackFrameId = if __Cr_op_eq_T_T_95895::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(
            isolate_it,
            unordered_map_Isolate_ptr_PerIsolateDebugData::end(&raw mut (*this).per_isolate_data_),
        ) {
            NO_ID
        } else {
            (*isolate_it.op_arrow()).second.stepping_frame
        };
        *ret = vector_i32::new();
        let _dead_breakpoints = rt::guard(ret);
        {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor(it, isolate);
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                'next: {
                    if !StackFrame::is_wasm_debug_break(StackFrameIterator::frame(it)) {
                        break 'next;
                    }
                    let at_trap = Code::builtin_id(StackFrame::LookupCode(StackFrameIterator::frame(it)).op_arrow())
                        == builtin::WasmTrapHandlerThrowTrap;
                    StackFrameIterator::Advance(it);
                    rt::check!(
                        !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase),
                        V8_Fatal,
                        c"!it.done()"
                    );
                    // Frames paused at a trap (rather than a breakpoint) are patched using
                    // kAfterWasmCall and do not need a dead breakpoint; skip the underlying
                    // Wasm frame.
                    if at_trap {
                        break 'next;
                    }
                    if !StackFrame::is_wasm(StackFrameIterator::frame(it)) {
                        break 'next;
                    }
                    let wasm_frame = WasmFrame::cast(StackFrameIterator::frame(it));
                    if StackFrame::id(wasm_frame as *const StackFrame) == stepping_frame {
                        break 'next;
                    }
                    if WasmFrame::native_module(wasm_frame) != (*this).native_module_ {
                        break 'next;
                    }
                    let code: *mut WasmCode = WasmFrame::wasm_code(wasm_frame);
                    if !WasmCode::is_liftoff(code)
                        || WasmCode::index(code) != func_index
                        || WasmCode::for_debugging(code) == 0
                    {
                        break 'next;
                    }
                    let offset = Self::DeadBreakpoint(this, wasm_frame, breakpoints);
                    if offset != 0 {
                        vector_i32::__Cr_push_back_T_7444b(ret, offset);
                    }
                }
                StackFrameIterator::Advance(it);
            }
        }
        sort___wrap_iter_i32_ptr(vector_i32::begin(ret), vector_i32::end(ret));
        vector_i32::__Cr_erase_T_T_dadc1(
            ret,
            __wrap_iter::<*const i32>::new_T_56(unique___wrap_iter_i32_ptr(
                vector_i32::begin(ret),
                vector_i32::end(ret),
            )),
            __wrap_iter::<*const i32>::new_T_56(vector_i32::end(ret)),
        );
        core::mem::forget(_dead_breakpoints);
    }

    #[inline]
    pub unsafe fn RecompileLiftoffWithBreakpoints(
        this: *mut Self,
        func_index: i32,
        offsets: base_Vector_d161b<i32>,
        dead_breakpoints: base_Vector_d161b<i32>,
    ) -> *mut WasmCode {
        let for_debugging: ForDebugging =
            if offsets.size() == 1 && *offsets.op_index(0) == 0 { kForStepping } else { kWithBreakpoints };
        // Check the cache first.
        let begin = vector_CachedDebuggingCode::begin(&raw mut (*this).cached_debugging_code_);
        let mut it = begin;
        let end = vector_CachedDebuggingCode::end(&raw mut (*this).cached_debugging_code_);
        while !__Cr_op_eq_T_T_bc68b::<DebugInfoImpl_CachedDebuggingCode>(it, end) {
            if (*it.op_arrow()).func_index == func_index
                && op_eq_173::<i32>(
                    &raw const (*it.op_arrow()).breakpoint_offsets,
                    __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_465_dbea9(offsets),
                )
                && op_eq_173::<i32>(
                    &raw const (*it.op_arrow()).dead_breakpoints,
                    __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_465_dbea9(dead_breakpoints),
                )
            {
                // Rotate the cache entry to the front (for LRU).
                while !__Cr_op_eq_T_T_bc68b::<DebugInfoImpl_CachedDebuggingCode>(it, begin) {
                    iter_swap_0cf2(it, it.__Cr_op_sub_isize_const_d33c5(1));
                    __wrap_iter::<*mut DebugInfoImpl_CachedDebuggingCode>::__Cr_op_dec_62b7f(&raw mut it);
                }
                if for_debugging == kWithBreakpoints {
                    // Re-install the code, in case it was replaced in the meantime.
                    NativeModule::ReinstallDebugCode((*this).native_module_, (*it.op_arrow()).code);
                }
                return (*it.op_arrow()).code;
            }
            __wrap_iter::<*mut DebugInfoImpl_CachedDebuggingCode>::__Cr_op_inc_0be8d(&raw mut it);
        }
        // Recompile the function with Liftoff, setting the new breakpoints.
        // Not thread-safe. The caller is responsible for locking {mutex_}.
        let mut env = CompilationEnv::ForModule((*this).native_module_);
        let _env = rt::guard(&raw mut env);
        let function = vector_WasmFunction::op_index_const(&raw const (*env.module).functions, func_index as usize);
        let wire_bytes = NativeModule::wire_bytes((*this).native_module_);
        let body = FunctionBody::new(
            (*function).sig,
            (*function).code.offset(),
            wire_bytes.begin().offset((*function).code.offset() as isize),
            wire_bytes.begin().offset((*function).code.end_offset() as isize),
        );
        let mut debug_sidetable = unique_ptr_DebugSideTable::new_157();
        let _debug_sidetable = rt::guard(&raw mut debug_sidetable);
        // Debug side tables for stepping are generated lazily.
        let generate_debug_sidetable = for_debugging == kWithBreakpoints;
        rt::local!(result, WasmCompilationResult);
        ExecuteLiftoffCompilation(
            result,
            &raw mut env,
            &raw const body,
            &LiftoffOptions {
                func_index,
                for_debugging,
                counter_updates: NativeModule::counter_updates((*this).native_module_),
                detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                breakpoints: offsets,
                dead_breakpoints,
                debug_sidetable: if generate_debug_sidetable {
                    &raw mut debug_sidetable
                } else {
                    std::ptr::null_mut::<unique_ptr_DebugSideTable>()
                },
                max_steps: std::ptr::null_mut::<i32>(),
                deopt_info_bytecode_offset: u32::MAX,
                deopt_location_kind: location_kind_for_deopt::kNone,
            },
        );
        let _result = rt::guard(result);
        // Liftoff compilation failure is a FATAL error. We rely on complete Liftoff
        // support for debugging.
        if !WasmCompilationResult::succeeded(result) {
            V8_Fatal(
                c"Liftoff compilation failed: %s".as_ptr(),
                rt::va!(LiftoffBailoutReasonToString((*result).bailout_reason)),
            );
        }
        let mut new_code = NativeModule::PublishCode(
            (*this).native_module_,
            NativeModule::AddCompiledCode((*this).native_module_, result),
        );
        if generate_debug_sidetable {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).debug_side_tables_mutex_));
            unordered_map_9650::emplace_WasmCode_ptr_ref_0c65(
                &raw mut (*this).debug_side_tables_,
                &raw mut new_code,
                &raw mut debug_sidetable,
            );
        }
        // Insert new code into the cache. Insert before existing elements for LRU.
        {
            rt::temp!(t_3, UniqueArray<i32, *mut i32>);
            rt::temp!(t_4, UniqueArray<i32, *mut i32>);
            rt::temp!(t_1, DebugInfoImpl_CachedDebuggingCode);
            vector_CachedDebuggingCode::insert___wrap_iter_const_CachedDebuggingCode_ptr(
                &raw mut (*this).cached_debugging_code_,
                __wrap_iter::<*const DebugInfoImpl_CachedDebuggingCode>::new_T_56(vector_CachedDebuggingCode::begin(
                    &raw mut (*this).cached_debugging_code_,
                )),
                {
                    let v_2 = t_1.p();
                    (*v_2).func_index = func_index;
                    base_UniqueCopyOf_T_189_36b79::<i32>(t_3.p(), offsets);
                    UniqueArray::<i32, *const i32>::base_ctor_T_79_7626b(
                        &raw mut (*v_2).breakpoint_offsets,
                        t_3.live(),
                    );
                    base_UniqueCopyOf_T_189_36b79::<i32>(t_4.p(), dead_breakpoints);
                    UniqueArray::<i32, *const i32>::base_ctor_T_79_7626b(&raw mut (*v_2).dead_breakpoints, t_4.live());
                    (*v_2).code = new_code;
                    t_1.live()
                },
            );
        }
        // Increase the ref count (for the cache entry).
        WasmCode::IncRef(new_code);
        // Remove exceeding element.
        if vector_CachedDebuggingCode::size(&raw const (*this).cached_debugging_code_) > Self::kMaxCachedDebuggingCode {
            // Put the code in the surrounding CodeRefScope to delay deletion until
            // after the mutex is released.
            WasmCodeRefScope::AddRef((*vector_CachedDebuggingCode::back(&raw mut (*this).cached_debugging_code_)).code);
            WasmCode::DecRefOnLiveCode(
                (*vector_CachedDebuggingCode::back(&raw mut (*this).cached_debugging_code_)).code,
            );
            vector_CachedDebuggingCode::__Cr_pop_back_67a2d(&raw mut (*this).cached_debugging_code_);
        }
        new_code
    }

    #[inline]
    pub unsafe fn SetBreakpoint(this: *mut Self, func_index: i32, offset: i32, isolate: *mut Isolate) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        // Hold the mutex while modifying breakpoints, to ensure consistency when
        // multiple isolates set/remove breakpoints at the same time.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // offset == 0 indicates flooding and should not happen here.
        // Get the set of previously set breakpoints, to check later whether a new
        // breakpoint was actually added.
        let mut all_breakpoints = rt::room!(vector_i32);
        Self::FindAllBreakpoints(&raw mut all_breakpoints, this, func_index);
        let _all_breakpoints = rt::guard(&raw mut all_breakpoints);
        let isolate_data = unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_op_index_Isolate_ptr_ref_37f5f(
            &raw mut (*this).per_isolate_data_,
            &raw const isolate,
        );
        let breakpoints = unordered_map_i32_vector_i32::__Cr_op_index_i32_ref_e493c(
            &raw mut (*isolate_data).breakpoints_per_function,
            &raw const func_index,
        );
        let mut insertion_point = lower_bound___wrap_iter_i32_ptr_i32(
            vector_i32::begin(breakpoints),
            vector_i32::end(breakpoints),
            &raw const offset,
        );
        if !__Cr_op_eq_T_T_bc68b::<i32>(insertion_point, vector_i32::end(breakpoints))
            && *insertion_point.op_deref() == offset
        {
            // The breakpoint is already set for this isolate.
            return;
        }
        vector_i32::__Cr_insert_T_T_d1c23(
            breakpoints,
            __wrap_iter::<*const i32>::new_T_56(insertion_point),
            &raw const offset,
        );
        // Find the insertion position within {all_breakpoints}.
        insertion_point = lower_bound___wrap_iter_i32_ptr_i32(
            vector_i32::begin(&raw mut all_breakpoints),
            vector_i32::end(&raw mut all_breakpoints),
            &raw const offset,
        );
        let breakpoint_exists =
            !__Cr_op_eq_T_T_bc68b::<i32>(insertion_point, vector_i32::end(&raw mut all_breakpoints))
                && *insertion_point.op_deref() == offset;
        if !breakpoint_exists {
            vector_i32::__Cr_insert_T_T_d1c23(
                &raw mut all_breakpoints,
                __wrap_iter::<*const i32>::new_T_56(insertion_point),
                &raw const offset,
            );
        }
        let mut dead_breakpoints = rt::room!(vector_i32);
        Self::DeadBreakpoints(
            &raw mut dead_breakpoints,
            this,
            func_index,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut all_breakpoints).to_Vector_const_i32_i32(),
            isolate,
        );
        let _dead_breakpoints = rt::guard(&raw mut dead_breakpoints);
        let new_code = Self::RecompileLiftoffWithBreakpoints(
            this,
            func_index,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut all_breakpoints).to_Vector_const_i32_i32(),
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut dead_breakpoints).to_Vector_const_i32_i32(),
        );
        Self::UpdateReturnAddresses(this, isolate, new_code, (*isolate_data).stepping_frame);
    }

    #[inline]
    pub unsafe fn FindAllBreakpoints(ret: *mut vector_i32, this: *mut Self, func_index: i32) {
        rt::local!(breakpoints, set_i32);
        set_i32::ctor(breakpoints);
        let _breakpoints = rt::guard(breakpoints);
        let mut begin_1 = unordered_map_Isolate_ptr_PerIsolateDebugData::begin(&raw mut (*this).per_isolate_data_);
        let end_1 = unordered_map_Isolate_ptr_PerIsolateDebugData::end(&raw mut (*this).per_isolate_data_);
        while !__Cr_op_eq_T_T_95895::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(begin_1, end_1) {
            'next: {
                let data = begin_1.op_deref();
                let it = unordered_map_i32_vector_i32::__Cr_find_i32_ref_9cb8f(
                    &raw mut (*data).second.breakpoints_per_function,
                    &raw const func_index,
                );
                if __Cr_op_eq_T_T_95895::<i32, vector_i32>(
                    it,
                    unordered_map_i32_vector_i32::end(&raw mut (*data).second.breakpoints_per_function),
                ) {
                    break 'next;
                }
                let range_2 = &raw mut (*it.op_arrow()).second;
                for offset in rt::values(vector_i32::begin(range_2).__i_, vector_i32::end(range_2).__i_) {
                    set_i32::__Cr_insert_i32_ref_4ba5f(breakpoints, &raw const offset);
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_ebb4>>::op_inc(&raw mut begin_1);
        }
        vector_i32::ctor_6bf9(
            ret,
            set_i32::__Cr_begin_23251::<__Cr___tree_node_51565<i32, i32>>(breakpoints),
            set_i32::__Cr_end_f4c17::<__Cr___tree_node_51565<i32, i32>>(breakpoints),
        );
    }

    #[inline]
    pub unsafe fn UpdateBreakpoints(
        this: *mut Self,
        func_index: i32,
        breakpoints: base_Vector_02473<i32>,
        isolate: *mut Isolate,
        stepping_frame: StackFrameId,
        dead_breakpoints: base_Vector_d161b<i32>,
    ) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        let new_code = Self::RecompileLiftoffWithBreakpoints(
            this,
            func_index,
            breakpoints.to_Vector_const_i32_i32(),
            dead_breakpoints,
        );
        Self::UpdateReturnAddresses(this, isolate, new_code, stepping_frame);
    }

    #[inline]
    pub unsafe fn FloodWithBreakpoints(this: *mut Self, frame: *mut WasmFrame, return_location: ReturnLocation) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        // 0 is an invalid offset used to indicate flooding.
        // Generate an additional source position for the current byte offset.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let new_code: *mut WasmCode = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            Self::RecompileLiftoffWithBreakpoints(
                this,
                FrameSummary_WasmFrameSummary::function_index(FrameSummary::AsWasm(t_1.live())) as i32,
                base_ArrayVector_T_243_66e3b::<i32, 1>(DebugInfoImpl_FloodWithBreakpoints_kFloodingBreakpoints.p()),
                base_Vector_d161b::<i32>::new(),
            )
        };
        Self::UpdateReturnAddress(this, frame, new_code, return_location);
        (*unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_op_index_Isolate_ptr_ref_82da0(
            &raw mut (*this).per_isolate_data_,
            &mut StackFrame::isolate(frame as *const StackFrame),
        ))
        .stepping_frame = StackFrame::id(frame as *const StackFrame);
    }
}

/// 0 is an invalid offset used to indicate flooding.
pub static DebugInfoImpl_FloodWithBreakpoints_kFloodingBreakpoints: rt::Const<[i32; 1]> = rt::Const::new(rt::zeroed());

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn IsFrameBlackboxed(this: *mut Self, frame: *mut WasmFrame) -> bool {
        let native_module = WasmFrame::native_module(frame);
        let summary: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            *FrameSummary::AsWasm(t_1.live())
        };
        let func_index = FrameSummary_WasmFrameSummary::function_index(&raw const summary) as i32;
        let func_code = (*vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            func_index as usize,
        ))
        .code;
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<Script, Script>(
                WasmFrame::script(frame),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Debug::IsFunctionBlackboxed(
            Isolate::debug(isolate),
            script,
            func_code.offset() as i32,
            func_code.end_offset() as i32,
        )
    }

    #[inline]
    pub unsafe fn PrepareStep(this: *mut Self, frame: *mut WasmFrame) -> bool {
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let code: *mut WasmCode = WasmFrame::wasm_code(frame);
        if !WasmCode::is_liftoff(code) {
            // Cannot step in TurboFan code.
            return false;
        }
        if Self::IsAtReturn(this, frame) {
            // Will return after this step.
            return false;
        }
        // Check if the frame is paused at a WasmDebugBreak builtin call, or waiting
        // for a call/trap to return.
        rt::local!(it, StackFrameIterator);
        StackFrameIterator::ctor(it, StackFrame::isolate(frame as *const StackFrame));
        let mut last_builtin = builtin::NoBuiltinId;
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            if StackFrame::id(StackFrameIterator::frame(it)) == StackFrame::id(frame as *const StackFrame) {
                break;
            }
            last_builtin = if StackFrame::is_wasm_debug_break(StackFrameIterator::frame(it)) {
                Code::builtin_id(StackFrame::LookupCode(StackFrameIterator::frame(it)).op_arrow())
            } else {
                builtin::NoBuiltinId
            };
            StackFrameIterator::Advance(it);
        }
        let return_location: ReturnLocation =
            if last_builtin == builtin::WasmDebugBreak { kAfterBreakpoint } else { kAfterWasmCall };
        Self::FloodWithBreakpoints(this, frame, return_location);
        true
    }

    #[inline]
    pub unsafe fn PrepareStepOutTo(this: *mut Self, frame: *mut WasmFrame) {
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let code: *mut WasmCode = WasmFrame::wasm_code(frame);
        if !WasmCode::is_liftoff(code) {
            // Cannot step out to TurboFan code.
            return;
        }
        Self::FloodWithBreakpoints(this, frame, kAfterWasmCall);
    }

    #[inline]
    pub unsafe fn ClearStepping_WasmFrame_ptr(this: *mut Self, frame: *mut WasmFrame) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let code: *mut WasmCode = WasmFrame::wasm_code(frame);
        if WasmCode::for_debugging(code) != kForStepping {
            return;
        }
        let func_index = WasmCode::index(code);
        let mut breakpoints = rt::room!(vector_i32);
        Self::FindAllBreakpoints(&raw mut breakpoints, this, func_index);
        let _breakpoints = rt::guard(&raw mut breakpoints);
        let mut dead_breakpoint = Self::DeadBreakpoint(
            this,
            frame,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut breakpoints).to_Vector_const_i32_i32(),
        );
        let dead_breakpoints: base_Vector_d161b<i32> = if dead_breakpoint == 0 {
            base_Vector_d161b::<i32>::new()
        } else {
            base_VectorOf_T_usize_249_a1b3f::<i32>(&raw mut dead_breakpoint, 1).to_Vector_const_i32_i32()
        };
        let new_code = Self::RecompileLiftoffWithBreakpoints(
            this,
            func_index,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut breakpoints).to_Vector_const_i32_i32(),
            dead_breakpoints,
        );
        Self::UpdateReturnAddress(this, frame, new_code, kAfterBreakpoint);
    }

    #[inline]
    pub unsafe fn ClearStepping(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_find_T_b8631(
            &raw mut (*this).per_isolate_data_,
            &raw const isolate,
        );
        if !__Cr_op_eq_T_T_95895::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(
            it,
            unordered_map_Isolate_ptr_PerIsolateDebugData::end(&raw mut (*this).per_isolate_data_),
        ) {
            (*it.op_arrow()).second.stepping_frame = NO_ID;
        }
    }

    #[inline]
    pub unsafe fn IsStepping(this: *mut Self, frame: *mut WasmFrame) -> bool {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        if Debug::last_step_action(Isolate::debug(isolate)) == StepInto
            || Debug::break_on_next_function_call(Isolate::debug(isolate))
            || Debug::scheduled_break_on_function_call(Isolate::debug(isolate))
        {
            return true;
        }
        if Debug::last_step_action(Isolate::debug(isolate)) == StepNone {
            return false;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_find_T_b8631(
            &raw mut (*this).per_isolate_data_,
            &raw const isolate,
        );
        !__Cr_op_eq_T_T_95895::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(
            it,
            unordered_map_Isolate_ptr_PerIsolateDebugData::end(&raw mut (*this).per_isolate_data_),
        ) && (*it.op_arrow()).second.stepping_frame == StackFrame::id(frame as *const StackFrame)
    }

    #[inline]
    pub unsafe fn RemoveBreakpoint(this: *mut Self, func_index: i32, position: i32, isolate: *mut Isolate) {
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        // Hold the mutex while modifying breakpoints, to ensure consistency when
        // multiple isolates set/remove breakpoints at the same time.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let function = vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module((*this).native_module_)).functions,
            func_index as usize,
        );
        let offset = position.wrapping_sub((*function).code.offset() as i32);
        let isolate_data = unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_op_index_Isolate_ptr_ref_37f5f(
            &raw mut (*this).per_isolate_data_,
            &raw const isolate,
        );
        let breakpoints = unordered_map_i32_vector_i32::__Cr_op_index_i32_ref_e493c(
            &raw mut (*isolate_data).breakpoints_per_function,
            &raw const func_index,
        );
        let insertion_point = lower_bound___wrap_iter_i32_ptr_i32(
            vector_i32::begin(breakpoints),
            vector_i32::end(breakpoints),
            &raw const offset,
        );
        if __Cr_op_eq_T_T_bc68b::<i32>(insertion_point, vector_i32::end(breakpoints)) {
            return;
        }
        if *insertion_point.op_deref() != offset {
            return;
        }
        vector_i32::__Cr_erase_T_95407(breakpoints, __wrap_iter::<*const i32>::new_T_56(insertion_point));
        let mut remaining = rt::room!(vector_i32);
        Self::FindAllBreakpoints(&raw mut remaining, this, func_index);
        let _remaining = rt::guard(&raw mut remaining);
        // If the breakpoint is still set in another isolate, don't remove it.
        if binary_search___wrap_iter_i32_ptr_i32(
            vector_i32::begin(&raw mut remaining),
            vector_i32::end(&raw mut remaining),
            &raw const offset,
        ) {
            return;
        }
        let mut dead_breakpoints = rt::room!(vector_i32);
        Self::DeadBreakpoints(
            &raw mut dead_breakpoints,
            this,
            func_index,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut remaining).to_Vector_const_i32_i32(),
            isolate,
        );
        let _dead_breakpoints = rt::guard(&raw mut dead_breakpoints);
        Self::UpdateBreakpoints(
            this,
            func_index,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut remaining),
            isolate,
            (*isolate_data).stepping_frame,
            base_VectorOf_T_256_c0fd9::<i32>(&raw mut dead_breakpoints).to_Vector_const_i32_i32(),
        );
    }

    #[inline]
    pub unsafe fn RemoveDebugSideTables(this: *mut Self, codes: base_Vector_d161b<*mut WasmCode>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).debug_side_tables_mutex_));
        for code in rt::values(codes.begin(), codes.end()) {
            unordered_map_9650::erase_WasmCode_ptr_ref(
                &raw mut (*this).debug_side_tables_,
                &raw const code as *const *const WasmCode,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDebugSideTableIfExists(this: *const Self, code: *const WasmCode) -> *mut DebugSideTable {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).debug_side_tables_mutex_));
        let it = unordered_map_9650::__Cr_find_T_const_f1e15(&raw const (*this).debug_side_tables_, &raw const code);
        if __Cr_op_eq_T_T_7a4cb::<*const WasmCode, unique_ptr_DebugSideTable>(
            it,
            unordered_map_9650::end_const(&raw const (*this).debug_side_tables_),
        ) {
            std::ptr::null_mut::<DebugSideTable>()
        } else {
            (*it.op_arrow()).second.get()
        }
    }

    #[inline]
    pub unsafe fn HasRemovedBreakpoints(removed: *const vector_i32, remaining: *const vector_i32) -> bool {
        for offset in rt::values(vector_i32::begin_const(removed).__i_, vector_i32::end_const(removed).__i_) {
            // Return true if we removed a breakpoint which is not part of remaining.
            if !binary_search___wrap_iter_const_i32_ptr_i32(
                vector_i32::begin_const(remaining),
                vector_i32::end_const(remaining),
                &raw const offset,
            ) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn RemoveIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let per_isolate_data_it = unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_find_T_b8631(
            &raw mut (*this).per_isolate_data_,
            &raw const isolate,
        );
        if __Cr_op_eq_T_T_95895::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(
            per_isolate_data_it,
            unordered_map_Isolate_ptr_PerIsolateDebugData::end(&raw mut (*this).per_isolate_data_),
        ) {
            return;
        }
        rt::local!(removed_per_function, unordered_map_i32_vector_i32);
        unordered_map_i32_vector_i32::ctor(
            removed_per_function,
            &raw mut (*per_isolate_data_it.op_arrow()).second.breakpoints_per_function,
        );
        let _removed_per_function = rt::guard(removed_per_function);
        unordered_map_Isolate_ptr_PerIsolateDebugData::__Cr_erase_T_d10a5(
            &raw mut (*this).per_isolate_data_,
            per_isolate_data_it,
        );
        let mut begin_1 = unordered_map_i32_vector_i32::begin(removed_per_function);
        let end_1 = unordered_map_i32_vector_i32::end(removed_per_function);
        while !__Cr_op_eq_T_T_95895::<i32, vector_i32>(begin_1, end_1) {
            {
                let entry = begin_1.op_deref();
                let func_index = (*entry).first;
                let removed = &raw mut (*entry).second;
                let mut remaining = rt::room!(vector_i32);
                Self::FindAllBreakpoints(&raw mut remaining, this, func_index);
                let _remaining = rt::guard(&raw mut remaining);
                if Self::HasRemovedBreakpoints(removed, &raw const remaining) {
                    Self::RecompileLiftoffWithBreakpoints(
                        this,
                        func_index,
                        base_VectorOf_T_256_c0fd9::<i32>(&raw mut remaining).to_Vector_const_i32_i32(),
                        base_Vector_d161b::<i32>::new(),
                    );
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_5bed>>::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).debug_side_tables_mutex_));
            result = result.wrapping_add(ContentSize_46::<
                *const WasmCode,
                unique_ptr_DebugSideTable,
                __Cr_hash_1c9ed<*const WasmCode>,
            >(&raw const (*this).debug_side_tables_));
            let mut begin_1 = unordered_map_9650::begin_const(&raw const (*this).debug_side_tables_);
            let end_1 = unordered_map_9650::end_const(&raw const (*this).debug_side_tables_);
            while !__Cr_op_eq_T_T_7a4cb::<*const WasmCode, unique_ptr_DebugSideTable>(begin_1, end_1) {
                let parts = begin_1.op_deref();
                let table = __Cr_get_T_604_94f2d::<*const WasmCode, unique_ptr_DebugSideTable>(parts);
                result = result.wrapping_add(DebugSideTable::EstimateCurrentMemoryConsumption((*table).op_arrow()));
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_a6ad>>::op_inc(&raw mut begin_1);
            }
        }
        {
            let _lock_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
            result = result.wrapping_add(ContentSize::<DebugInfoImpl_CachedDebuggingCode>(
                &raw const (*this).cached_debugging_code_,
            ));
            for code in rt::each(
                vector_CachedDebuggingCode::begin_const(&raw const (*this).cached_debugging_code_).__i_,
                vector_CachedDebuggingCode::end_const(&raw const (*this).cached_debugging_code_).__i_,
            ) {
                result = result.wrapping_add(
                    UniqueArray::<i32, *const i32>::size(&raw const (*code).breakpoint_offsets)
                        .wrapping_add(UniqueArray::<i32, *const i32>::size(&raw const (*code).dead_breakpoints))
                        .wrapping_mul(size_of::<i32>()),
                );
            }
            result = result.wrapping_add(ContentSize_46::<
                *mut Isolate,
                DebugInfoImpl_PerIsolateDebugData,
                __Cr_hash_1c9ed<*mut Isolate>,
            >(&raw const (*this).per_isolate_data_));
            let mut begin_3 =
                unordered_map_Isolate_ptr_PerIsolateDebugData::begin_const(&raw const (*this).per_isolate_data_);
            let end_3 = unordered_map_Isolate_ptr_PerIsolateDebugData::end_const(&raw const (*this).per_isolate_data_);
            while !__Cr_op_eq_T_T_7a4cb::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(begin_3, end_3) {
                let parts_2 = begin_3.op_deref();
                let data = __Cr_get_T_604_94f2d::<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>(parts_2);
                // Inlined handling of {PerIsolateDebugData}.
                result = result.wrapping_add(ContentSize_46::<i32, vector_i32, __Cr_hash_27b25<i32>>(
                    &raw const (*data).breakpoints_per_function,
                ));
                let mut begin_4 =
                    unordered_map_i32_vector_i32::begin_const(&raw const (*data).breakpoints_per_function);
                let end_4 = unordered_map_i32_vector_i32::end_const(&raw const (*data).breakpoints_per_function);
                while !__Cr_op_eq_T_T_7a4cb::<i32, vector_i32>(begin_4, end_4) {
                    let parts_3 = begin_4.op_deref();
                    let breakpoints = __Cr_get_T_604_94f2d::<i32, vector_i32>(parts_3);
                    result = result.wrapping_add(ContentSize::<i32>(breakpoints));
                    __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_5bed>>::op_inc(&raw mut begin_4);
                }
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_ebb4>>::op_inc(&raw mut begin_3);
            }
        }
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"DebugInfo: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl_FrameInspectionScope {
    pub wasm_code_ref_scope: WasmCodeRefScope,
    pub code: *mut WasmCode,
    pub pc_offset: i32,
    pub debug_side_table: *const DebugSideTable,
    pub debug_side_table_entry: *const DebugSideTable_Entry,
}

impl rt::Destroy for DebugInfoImpl_FrameInspectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugInfoImpl_FrameInspectionScope) { DebugInfoImpl_FrameInspectionScope::dtor(this) }
}

impl DebugInfoImpl_FrameInspectionScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCodeRefScope::dtor(&raw mut (*this).wasm_code_ref_scope); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, debug_info: *mut DebugInfoImpl, pc: usize, isolate: *mut Isolate) {
        WasmCodeRefScope::ctor(&raw mut (*this).wasm_code_ref_scope);
        (*this).code = WasmCodeManager::LookupCode_Isolate_ptr(GetWasmCodeManager(), isolate, pc);
        (*this).pc_offset = pc.wrapping_sub(WasmCode::instruction_start((*this).code)) as i32;
        (*this).debug_side_table = if WasmCode::is_inspectable((*this).code) {
            DebugInfoImpl::GetDebugSideTable(debug_info, (*this).code)
        } else {
            std::ptr::null::<DebugSideTable>()
        };
        (*this).debug_side_table_entry = if !(*this).debug_side_table.is_null() {
            DebugSideTable::GetEntry((*this).debug_side_table, (*this).pc_offset)
        } else {
            std::ptr::null::<DebugSideTable_Entry>()
        };
    }

    #[inline]
    pub unsafe fn is_inspectable(this: *const Self) -> bool { !(*this).debug_side_table_entry.is_null() }
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn GetDebugSideTable(this: *mut Self, code: *mut WasmCode) -> *const DebugSideTable {
        {
            // Only hold the mutex temporarily. We can't hold it while generating the
            // debug side table, because compilation takes the {NativeModule} lock.
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).debug_side_tables_mutex_));
            let it = unordered_map_9650::__Cr_find_T_d7085(
                &raw mut (*this).debug_side_tables_,
                &raw const code as *const *const WasmCode,
            );
            if !__Cr_op_eq_T_T_95895::<*const WasmCode, unique_ptr_DebugSideTable>(
                it,
                unordered_map_9650::end(&raw mut (*this).debug_side_tables_),
            ) {
                return (*it.op_arrow()).second.get();
            }
        }
        // Otherwise create the debug side table now.
        let mut debug_side_table = GenerateLiftoffDebugSideTable(code);
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        let ret_ = debug_side_table.get();
        // Check cache again, maybe another thread concurrently generated a debug
        // side table already.
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).debug_side_tables_mutex_));
            let slot = unordered_map_9650::op_index_WasmCode_ptr_ref(
                &raw mut (*this).debug_side_tables_,
                &raw const code as *const *const WasmCode,
            );
            if !op_eq::<DebugSideTable, __Cr_default_delete_b7b17<DebugSideTable>>(
                *slot,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return (*slot).get();
            }
            unique_ptr_DebugSideTable::op_assign_unique_ptr_DebugSideTable_ref(slot, &raw mut debug_side_table);
        }
        // Print the code together with the debug table, if requested.
        WasmCode::MaybePrint(code);
        ret_
    }

    /// Get the value of a local (including parameters) or stack value. Stack
    /// values follow the locals in the same index space.
    #[inline]
    pub unsafe fn GetValue(
        this: *const Self,
        debug_side_table: *const DebugSideTable,
        debug_side_table_entry: *const DebugSideTable_Entry,
        index: i32,
        stack_frame_base: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        let value = DebugSideTable::FindValue(debug_side_table, debug_side_table_entry, index);
        if DebugSideTable_Entry_Value::is_constant(value) {
            match (*value).type_.base.kind() {
                kI32 => {
                    return {
                        rt::local!(v_1, WasmValue);
                        WasmValue::ctor_i32(v_1, (*value).i32_const);
                        *v_1
                    };
                }
                kI64 => {
                    return {
                        rt::local!(v_2, WasmValue);
                        WasmValue::ctor_isize(v_2, (*value).i32_const as isize);
                        *v_2
                    };
                }
                kF32 => {
                    return {
                        rt::local!(v_3, WasmValue);
                        WasmValue::ctor_Float32(v_3, Float32::FromBits((*value).i32_const as u32));
                        *v_3
                    };
                }
                kF64 => {
                    return {
                        rt::local!(v_4, WasmValue);
                        WasmValue::ctor_Float64(v_4, Float64::FromBits((*value).i32_const as usize));
                        *v_4
                    };
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        if DebugSideTable_Entry_Value::is_register(value) {
            let reg = LiftoffRegister::from_liftoff_code(*(*value).reg_code());
            let gp_addr = DebugInfoImpl_GetValue_Lambda { debug_break_fp };
            if reg.is_gp_pair() {
                let low_word = base_ReadUnalignedValue_usize_28_77a81::<u32>(DebugInfoImpl_GetValue_Lambda::call(
                    &raw const gp_addr,
                    reg.low_gp(),
                ));
                let high_word = base_ReadUnalignedValue_usize_28_77a81::<u32>(DebugInfoImpl_GetValue_Lambda::call(
                    &raw const gp_addr,
                    reg.high_gp(),
                ));
                return {
                    rt::local!(v_5, WasmValue);
                    WasmValue::ctor_usize(v_5, ((high_word as usize) << 32) | low_word as usize);
                    *v_5
                };
            }
            if reg.is_gp() {
                if kWasmI32.op_eq((*value).type_) {
                    let addr = DebugInfoImpl_GetValue_Lambda::call(&raw const gp_addr, reg.gp());
                    return {
                        rt::local!(v_6, WasmValue);
                        WasmValue::ctor_u32(v_6, base_ReadUnalignedValue_usize_28_77a81::<u32>(addr));
                        *v_6
                    };
                } else if kWasmI64.op_eq((*value).type_) {
                    return {
                        rt::local!(v_7, WasmValue);
                        WasmValue::ctor_usize(
                            v_7,
                            base_ReadUnalignedValue_usize_28_77a81::<usize>(DebugInfoImpl_GetValue_Lambda::call(
                                &raw const gp_addr,
                                reg.gp(),
                            )),
                        );
                        *v_7
                    };
                } else if (*value).type_.base.is_ref() {
                    let obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        Tagged_Object::new_usize(base_ReadUnalignedValue_usize_28_77a81::<usize>(
                            DebugInfoImpl_GetValue_Lambda::call(&raw const gp_addr, reg.gp()),
                        )),
                        isolate,
                    );
                    // TODO(jkummerow): Consider changing {value->type} to be a
                    // CanonicalValueType.
                    return {
                        rt::local!(v_8, WasmValue);
                        WasmValue::ctor_DirectHandle_Object(
                            v_8,
                            obj,
                            WasmModule::canonical_type((*value).module, (*value).type_),
                        );
                        *v_8
                    };
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            let code = reg.fp().base.code() as i32;
            let spilled_addr =
                debug_break_fp.wrapping_add(WasmDebugBreakFrameConstants::GetPushedFpRegisterOffset(code) as usize);
            if kWasmF32.op_eq((*value).type_) {
                return {
                    rt::local!(v_9, WasmValue);
                    WasmValue::ctor_f32(v_9, base_ReadUnalignedValue_usize_28_77a81::<f32>(spilled_addr));
                    *v_9
                };
            } else if kWasmF64.op_eq((*value).type_) {
                return {
                    rt::local!(v_10, WasmValue);
                    WasmValue::ctor_f64(v_10, base_ReadUnalignedValue_usize_28_77a81::<f64>(spilled_addr));
                    *v_10
                };
            } else if kWasmS128.op_eq((*value).type_) {
                return {
                    rt::local!(v_11, WasmValue);
                    WasmValue::ctor_Simd128(
                        v_11,
                        Simd128::new_array_i8_16(ReadUnalignedValue_array_i8_16(spilled_addr)),
                    );
                    *v_11
                };
            } else {
                // All other cases should have been handled above.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // Otherwise load the value from the stack.
        let stack_address = stack_frame_base.wrapping_sub(*(*value).stack_offset() as usize);
        match (*value).type_.base.kind() {
            kI32 => {
                return {
                    rt::local!(v_12, WasmValue);
                    WasmValue::ctor_i32(v_12, base_ReadUnalignedValue_usize_28_77a81::<i32>(stack_address));
                    *v_12
                };
            }
            kI64 => {
                return {
                    rt::local!(v_13, WasmValue);
                    WasmValue::ctor_isize(v_13, base_ReadUnalignedValue_usize_28_77a81::<isize>(stack_address));
                    *v_13
                };
            }
            kF32 => {
                return {
                    rt::local!(v_14, WasmValue);
                    WasmValue::ctor_f32(v_14, base_ReadUnalignedValue_usize_28_77a81::<f32>(stack_address));
                    *v_14
                };
            }
            kF64 => {
                return {
                    rt::local!(v_15, WasmValue);
                    WasmValue::ctor_f64(v_15, base_ReadUnalignedValue_usize_28_77a81::<f64>(stack_address));
                    *v_15
                };
            }
            kS128 => {
                return {
                    rt::local!(v_16, WasmValue);
                    WasmValue::ctor_Simd128(
                        v_16,
                        Simd128::new_array_i8_16(ReadUnalignedValue_array_i8_16(stack_address)),
                    );
                    *v_16
                };
            }
            kRef | kRefNull => {
                let obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    Tagged_Object::new_usize(base_ReadUnalignedValue_usize_28_77a81::<usize>(stack_address)),
                    isolate,
                );
                return {
                    rt::local!(v_17, WasmValue);
                    WasmValue::ctor_DirectHandle_Object(
                        v_17,
                        obj,
                        WasmModule::canonical_type((*value).module, (*value).type_),
                    );
                    *v_17
                };
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl_GetValue_Lambda {
    pub debug_break_fp: usize,
}

impl DebugInfoImpl_GetValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register) -> usize {
        (*this)
            .debug_break_fp
            .wrapping_add(WasmDebugBreakFrameConstants::GetPushedGpRegisterOffset(reg.base.code() as i32) as usize)
    }
}

impl DebugInfoImpl {
    /// After installing a Liftoff code object with a different set of breakpoints,
    /// update return addresses on the stack so that execution resumes in the new
    /// code. The frame layout itself should be independent of breakpoints.
    #[inline]
    pub unsafe fn UpdateReturnAddresses(
        this: *mut Self,
        isolate: *mut Isolate,
        new_code: *mut WasmCode,
        stepping_frame: StackFrameId,
    ) {
        rt::local!(it, StackFrameIterator);
        StackFrameIterator::ctor(it, isolate);
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            'next: {
                let at_debug_break = StackFrame::is_wasm_debug_break(StackFrameIterator::frame(it));
                let mut at_trap = false;
                if at_debug_break {
                    at_trap = Code::builtin_id(StackFrame::LookupCode(StackFrameIterator::frame(it)).op_arrow())
                        == builtin::WasmTrapHandlerThrowTrap;
                    StackFrameIterator::Advance(it);
                    rt::check!(
                        !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase),
                        V8_Fatal,
                        c"!it.done()"
                    );
                }
                if !StackFrame::is_wasm(StackFrameIterator::frame(it)) {
                    break 'next;
                }
                let frame = WasmFrame::cast(StackFrameIterator::frame(it));
                if WasmFrame::native_module(frame) != WasmCode::native_module(new_code) {
                    break 'next;
                }
                let code: *mut WasmCode = WasmFrame::wasm_code(frame);
                if !WasmCode::is_liftoff(code) || WasmCode::index(code) != WasmCode::index(new_code) {
                    break 'next;
                }
                if StackFrame::id(frame as *const StackFrame) == stepping_frame {
                    break 'next;
                }
                let return_location: ReturnLocation =
                    if at_debug_break && !at_trap { kAfterBreakpoint } else { kAfterWasmCall };
                Self::UpdateReturnAddress(this, frame, new_code, return_location);
            }
            StackFrameIterator::Advance(it);
        }
    }

    #[inline]
    pub unsafe fn UpdateReturnAddress(
        this: *mut Self,
        frame: *mut WasmFrame,
        new_code: *mut WasmCode,
        return_location: ReturnLocation,
    ) {
        let summary: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            *FrameSummary::AsWasm(t_1.live())
        };
        // Only OSR-patch frames that are already running debugging code. The frame
        // layout of non-debugging Liftoff code is *not* identical to debugging
        // Liftoff code (debugging code spills register-held operand-stack slots in
        // OOL stubs and reserves a strictly larger frame), so resuming a
        // non-debugging frame in debugging code can write below SP and corrupt the
        // tagged-slot map.
        if WasmCode::for_debugging(WasmFrame::wasm_code(frame)) == 0 {
            return;
        }
        let new_pc =
            FindNewPC(frame, new_code, FrameSummary_WasmFrameSummary::code_offset(&raw const summary), return_location);
        *Memory::<usize>(StackFrame::fp(frame as *const StackFrame).wrapping_sub(kOSRTargetOffset as usize)) = new_pc;
        // The frame position should still be the same after OSR.
    }

    #[inline]
    pub unsafe fn IsAtReturn(this: *mut Self, frame: *mut WasmFrame) -> bool {
        let summary: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            *FrameSummary::AsWasm(t_1.live())
        };
        let position = FrameSummary_WasmFrameSummary::SourcePosition(&raw const summary);
        let native_module = WasmFrame::native_module(frame);
        let opcode = *NativeModule::wire_bytes(native_module).op_index(position as usize);
        if opcode as i32 == kExprReturn as i32 {
            return true;
        }
        // Another implicit return is at the last kExprEnd in the function body.
        let func_index = FrameSummary_WasmFrameSummary::function_index(&raw const summary) as i32;
        let code = (*vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            func_index as usize,
        ))
        .code;
        position as usize == code.end_offset().wrapping_sub(1) as usize
    }
}

/// Isolate-specific data, for debugging modules that are shared by multiple
/// isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl_PerIsolateDebugData {
    /// Keeps track of the currently set breakpoints (by offset within that
    /// function).
    pub breakpoints_per_function: unordered_map_i32_vector_i32,
    /// Store the frame ID when stepping, to avoid overwriting that frame when
    /// setting or removing a breakpoint.
    pub stepping_frame: StackFrameId,
}

impl DebugInfoImpl_PerIsolateDebugData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { breakpoints_per_function: unordered_map_i32_vector_i32::new(), stepping_frame: NO_ID }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_i32_vector_i32::__Cr_dtor_9c003(&raw mut (*this).breakpoints_per_function);
    }
}

impl DebugInfoImpl {
    /// Cache a fixed number of WasmCode objects that were generated for debugging.
    /// This is useful especially in stepping, because stepping code is cleared on
    /// every pause and re-installed on the next step.
    /// This is a LRU cache (most recently used entries first).
    pub const kMaxCachedDebuggingCode: usize = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl_CachedDebuggingCode {
    pub func_index: i32,
    pub breakpoint_offsets: UniqueArray<i32, *const i32>,
    pub dead_breakpoints: UniqueArray<i32, *const i32>,
    pub code: *mut WasmCode,
}

impl rt::Destroy for DebugInfoImpl_CachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugInfoImpl_CachedDebuggingCode) { DebugInfoImpl_CachedDebuggingCode::dtor(this) }
}

impl DebugInfoImpl_CachedDebuggingCode {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).func_index = (*p1).func_index;
        UniqueArray::<i32, *const i32>::base_ctor_T_79_54fb1(
            &raw mut (*this).breakpoint_offsets,
            &raw mut (*p1).breakpoint_offsets,
        );
        UniqueArray::<i32, *const i32>::base_ctor_T_79_54fb1(
            &raw mut (*this).dead_breakpoints,
            &raw mut (*p1).dead_breakpoints,
        );
        (*this).code = (*p1).code;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).func_index = (*p1).func_index;
        UniqueArray::<i32, *const i32>::base_op_assign_T_85_47bdb(
            &raw mut (*this).breakpoint_offsets,
            &raw mut (*p1).breakpoint_offsets,
        );
        UniqueArray::<i32, *const i32>::base_op_assign_T_85_47bdb(
            &raw mut (*this).dead_breakpoints,
            &raw mut (*p1).dead_breakpoints,
        );
        (*this).code = (*p1).code;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<i32, *const i32>::base_dtor_e54b7(&raw mut (*this).dead_breakpoints);
        UniqueArray::<i32, *const i32>::base_dtor_e54b7(&raw mut (*this).breakpoint_offsets);
    }
}

impl DebugInfo {
    pub unsafe fn ctor(this: *mut Self, native_module: *mut NativeModule) {
        (*this).impl_ = make_unique_DebugInfoImpl_0(native_module);
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_DebugInfoImpl::__Cr_dtor_72386(&raw mut (*this).impl_); }

    /// For the frame inspection methods below:
    /// {fp} is the frame pointer of the Liftoff frame, {debug_break_fp} that of
    /// the {WasmDebugBreak} frame (if any).
    pub unsafe fn GetNumLocals(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        DebugInfoImpl::GetNumLocals((*this).impl_.op_arrow(), pc, isolate)
    }

    pub unsafe fn GetLocalValue(
        this: *mut Self,
        local: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        DebugInfoImpl::GetLocalValue((*this).impl_.op_arrow(), local, pc, fp, debug_break_fp, isolate)
    }

    pub unsafe fn GetStackDepth(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        DebugInfoImpl::GetStackDepth((*this).impl_.op_arrow(), pc, isolate)
    }

    pub unsafe fn GetStackValue(
        this: *mut Self,
        index: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        DebugInfoImpl::GetStackValue((*this).impl_.op_arrow(), index, pc, fp, debug_break_fp, isolate)
    }

    pub unsafe fn GetFunctionAtAddress(this: *mut Self, pc: usize, isolate: *mut Isolate) -> *const WasmFunction {
        DebugInfoImpl::GetFunctionAtAddress((*this).impl_.op_arrow(), pc, isolate)
    }

    pub unsafe fn SetBreakpoint(this: *mut Self, func_index: i32, offset: i32, current_isolate: *mut Isolate) {
        DebugInfoImpl::SetBreakpoint((*this).impl_.op_arrow(), func_index, offset, current_isolate);
    }

    pub unsafe fn IsFrameBlackboxed(this: *mut Self, frame: *mut WasmFrame) -> bool {
        DebugInfoImpl::IsFrameBlackboxed((*this).impl_.op_arrow(), frame)
    }

    /// Returns true if we stay inside the passed frame (or a called frame) after
    /// the step. False if the frame will return after the step.
    pub unsafe fn PrepareStep(this: *mut Self, frame: *mut WasmFrame) -> bool {
        DebugInfoImpl::PrepareStep((*this).impl_.op_arrow(), frame)
    }

    pub unsafe fn PrepareStepOutTo(this: *mut Self, frame: *mut WasmFrame) {
        DebugInfoImpl::PrepareStepOutTo((*this).impl_.op_arrow(), frame);
    }

    pub unsafe fn ClearStepping(this: *mut Self, isolate: *mut Isolate) {
        DebugInfoImpl::ClearStepping((*this).impl_.op_arrow(), isolate);
    }

    /// Remove stepping code from a single frame; this is a performance
    /// optimization only, hitting debug breaks while not stepping and not at a set
    /// breakpoint would be unobservable otherwise.
    pub unsafe fn ClearStepping_WasmFrame_ptr(this: *mut Self, frame: *mut WasmFrame) {
        DebugInfoImpl::ClearStepping_WasmFrame_ptr((*this).impl_.op_arrow(), frame);
    }

    pub unsafe fn IsStepping(this: *mut Self, frame: *mut WasmFrame) -> bool {
        DebugInfoImpl::IsStepping((*this).impl_.op_arrow(), frame)
    }

    pub unsafe fn RemoveBreakpoint(this: *mut Self, func_index: i32, offset: i32, current_isolate: *mut Isolate) {
        DebugInfoImpl::RemoveBreakpoint((*this).impl_.op_arrow(), func_index, offset, current_isolate);
    }

    pub unsafe fn RemoveDebugSideTables(this: *mut Self, code: base_Vector_d161b<*mut WasmCode>) {
        DebugInfoImpl::RemoveDebugSideTables((*this).impl_.op_arrow(), code);
    }

    /// Return the debug side table for the given code object, but only if it has
    /// already been created. This will never trigger generation of the table.
    pub unsafe fn GetDebugSideTableIfExists(this: *const Self, code: *const WasmCode) -> *mut DebugSideTable {
        DebugInfoImpl::GetDebugSideTableIfExists((*this).impl_.op_arrow(), code)
    }

    pub unsafe fn RemoveIsolate(this: *mut Self, isolate: *mut Isolate) {
        DebugInfoImpl::RemoveIsolate((*this).impl_.op_arrow(), isolate);
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        DebugInfoImpl::EstimateCurrentMemoryConsumption((*this).impl_.op_arrow())
    }
}

/// Return the next breakable position at or after {offset_in_func} in function
/// {func_index}, or 0 if there is none.
/// Note that 0 is never a breakable position in wasm, since the first byte
/// contains the locals count for the function.
pub unsafe fn FindNextBreakablePosition(native_module: *mut NativeModule, func_index: i32, offset_in_func: i32) -> i32 {
    rt::local!(zone, Zone);
    Zone::ctor(zone, WasmEngine::allocator(GetWasmEngine()), c"FindNextBreakablePosition".as_ptr());
    let _zone = rt::guard(zone);
    let mut locals = BodyLocalDecls::new();
    let module_start = NativeModule::wire_bytes(native_module).begin();
    let func = vector_WasmFunction::op_index_const(
        &raw const (*NativeModule::module(native_module)).functions,
        func_index as usize,
    );
    rt::local!(iterator, BytecodeIterator);
    BytecodeIterator::ctor_BodyLocalDecls_ptr(
        iterator,
        module_start.offset((*func).code.offset() as isize),
        module_start.offset((*func).code.end_offset() as isize),
        &raw mut locals,
        zone,
    );
    let _iterator = rt::guard(iterator);
    if offset_in_func < 0 {
        return 0;
    }
    while BytecodeIterator::has_next(iterator) {
        'next: {
            if Decoder::pc_offset(iterator as *const Decoder) < offset_in_func as u32 {
                break 'next;
            }
            if !WasmOpcodes::IsBreakable(BytecodeIterator::current(iterator)) {
                break 'next;
            }
            return Decoder::pc_offset(iterator as *const Decoder) as i32;
        }
        BytecodeIterator::next(iterator);
    }
    0
}

pub unsafe fn SetBreakOnEntryFlag(script: internal_Tagged_c3d49<Script, Tagged_HeapObject>, enabled: bool) {
    if Script::break_on_entry(script.op_arrow()) == enabled {
        return;
    }
    Script::set_break_on_entry(script.op_arrow(), enabled);
    // Update the "break_on_entry" flag on all live instances.
    let weak_instance_list = Script::wasm_weak_instance_list(script.op_arrow());
    let isolate = Isolate::Current();
    let weak_instance_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
        weak_instance_list.op_arrow(),
    ));
    for i in 0..weak_instance_len {
        if WeakArrayList::Get(weak_instance_list.op_arrow(), i)
            .base
            .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
        {
            continue;
        }
        let instance = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmInstanceObject>(
            WeakArrayList::Get(weak_instance_list.op_arrow(), i)
                .base
                .GetHeapObject::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            SourceLocation::CurrentIfDebug(),
        );
        WasmTrustedInstanceData::set_break_on_entry(
            WasmInstanceObject::trusted_data(instance.op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
            enabled as u8,
        );
    }
}

impl WasmScript {
    pub unsafe fn SetBreakPoint(
        script: DirectHandle<Script>,
        position: *mut i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if *position < 0 {
            return false;
        }
        // Find the function for this breakpoint.
        let mut native_module =
            Script::wasm_native_module(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        let func_index = GetContainingWasmFunction(module, *position as u32);
        if func_index < 0 {
            return false;
        }
        let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize);
        let offset_in_func = (*position).wrapping_sub((*func).code.offset() as i32);
        let breakable_offset = FindNextBreakablePosition(
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            func_index,
            offset_in_func,
        );
        if breakable_offset == 0 {
            return false;
        }
        *position = ((*func).code.offset() as i32).wrapping_add(breakable_offset);
        Self::SetBreakPointForFunction(script, func_index, breakable_offset, break_point)
    }

    pub unsafe fn SetInstrumentationBreakpoint(script: DirectHandle<Script>, break_point: DirectHandle<BreakPoint>) {
        // Special handling for on-entry breakpoints.
        Self::AddBreakpointToInfo(script, Self::kOnEntryBreakpointPosition, break_point);
        // Update the "break_on_entry" flag on all live instances.
        SetBreakOnEntryFlag(script.internal_op_deref_const_6bcd5(), true);
    }

    pub unsafe fn SetBreakPointOnFirstBreakableForFunction(
        script: DirectHandle<Script>,
        func_index: i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if func_index < 0 {
            return false;
        }
        let offset_in_func: i32 = 0;
        let mut native_module =
            Script::wasm_native_module(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let breakable_offset = FindNextBreakablePosition(
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            func_index,
            offset_in_func,
        );
        if breakable_offset == 0 {
            return false;
        }
        Self::SetBreakPointForFunction(script, func_index, breakable_offset, break_point)
    }

    pub unsafe fn SetBreakPointForFunction(
        script: DirectHandle<Script>,
        func_index: i32,
        offset: i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        let isolate = Isolate::Current();
        // Find the function for this breakpoint.
        let mut native_module =
            Script::wasm_native_module(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize);
        // Insert new break point into {wasm_breakpoint_infos} of the script.
        Self::AddBreakpointToInfo(script, ((*func).code.offset() as i32).wrapping_add(offset), break_point);
        DebugInfo::SetBreakpoint(
            NativeModule::GetDebugInfo(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)),
            func_index,
            offset,
            isolate,
        );
        true
    }
}

pub unsafe fn GetBreakpointPos(break_point_info_or_undef: Tagged_Object) -> i32 {
    if IsUndefined(break_point_info_or_undef) {
        return kMaxInt;
    }
    BreakPointInfo::source_position(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
            break_point_info_or_undef,
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    )
}

pub unsafe fn FindBreakpointInfoInsertPos(
    breakpoint_infos: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    position: i32,
) -> i32 {
    // Find insert location via binary search, taking care of undefined values on
    // the right. {position} is either {kOnEntryBreakpointPosition} (which is -1),
    // or positive.
    let mut left: i32 = 0; // inclusive
    let mut right = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        breakpoint_infos.op_arrow() as *const FixedArrayBase,
    )) as i32; // exclusive
    while right.wrapping_sub(left) > 1 {
        let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
        let mid_obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            breakpoint_infos.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            mid as u32,
        );
        if GetBreakpointPos(mid_obj) <= position {
            left = mid;
        } else {
            right = mid;
        }
    }
    let left_pos = GetBreakpointPos(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
        breakpoint_infos.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
        left as u32,
    ));
    if left_pos < position { left.wrapping_add(1) } else { left }
}

pub unsafe fn HasBreakpointAtPosition(script: internal_Tagged_c3d49<Script, Tagged_HeapObject>, position: i32) -> bool {
    if !Script::has_wasm_breakpoint_infos(script.op_arrow()) {
        return false;
    }
    let breakpoint_infos = Script::wasm_breakpoint_infos(script.op_arrow());
    let pos = FindBreakpointInfoInsertPos(breakpoint_infos, position);
    pos < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        breakpoint_infos.op_arrow() as *const FixedArrayBase,
    )) as i32
        && GetBreakpointPos(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            breakpoint_infos.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            pos as u32,
        )) == position
}

pub unsafe fn AnyOtherScriptHasBreakpointAtPosition(
    isolate: *mut Isolate,
    script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    native_module: *mut NativeModule,
    position: i32,
) -> bool {
    let wasm_scripts = Debug::wasm_scripts_with_break_points(Isolate::debug(isolate));
    if wasm_scripts.is_null() {
        return false;
    }
    let wasm_scripts_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
        wasm_scripts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ));
    for i in 0..wasm_scripts_len {
        let mut raw_script = Tagged_HeapObject::new();
        if !WeakArrayList::Get(wasm_scripts.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut raw_script,
            )
        {
            continue;
        }
        let other_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            raw_script,
            SourceLocation::CurrentIfDebug(),
        );
        if other_script.base.base.op_eq::<1>(script.base.base) {
            continue;
        }
        if CppGCManaged_Ptr::<NativeModule>::raw(&mut rt::scoped(Script::wasm_native_module(other_script.op_arrow())).0)
            != native_module
        {
            continue;
        }
        if HasBreakpointAtPosition(other_script, position) {
            return true;
        }
    }
    false
}

impl WasmScript {
    pub unsafe fn ClearBreakPoint(
        script: DirectHandle<Script>,
        position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if !Script::has_wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        let isolate = Isolate::Current();
        let breakpoint_infos = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Script::wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let int_pos = FindBreakpointInfoInsertPos(breakpoint_infos.internal_op_deref_const_6bcd5(), position);
        let pos = int_pos as u32;
        let breakpoint_infos_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        // Does a BreakPointInfo object already exist for this position?
        if pos == breakpoint_infos_len
            || GetBreakpointPos(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                pos,
            )) != position
        {
            return false;
        }
        let info = DirectHandle::<BreakPointInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    pos,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        BreakPointInfo::ClearBreakPoint(isolate, info, break_point);
        // Check if there are no more breakpoints at this location.
        if BreakPointInfo::GetBreakPointCount(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) == 0
        {
            // Update array by moving breakpoints up one position.
            for i in pos..breakpoint_infos_len.wrapping_sub(1) {
                let entry = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i.wrapping_add(1),
                );
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    entry,
                    kDefaultMode,
                );
                if IsUndefined(entry) {
                    break;
                }
            }
            // Make sure last array element is empty as a result.
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                breakpoint_infos_len.wrapping_sub(1),
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                ),
                SKIP_WRITE_BARRIER,
            );
            if BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == Debug::kInstrumentationId
            {
                // Special handling for instrumentation breakpoints.
                SetBreakOnEntryFlag(script.internal_op_deref_const_6bcd5(), false);
            } else {
                let mut native_module =
                    Script::wasm_native_module(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                let _native_module = rt::guard(&raw mut native_module);
                if !AnyOtherScriptHasBreakpointAtPosition(
                    isolate,
                    script.internal_op_deref_const_6bcd5(),
                    CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
                    position,
                ) {
                    // Remove the breakpoint from DebugInfo and recompile.
                    let module =
                        NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
                    let func_index = GetContainingWasmFunction(module, position as u32);
                    DebugInfo::RemoveBreakpoint(
                        NativeModule::GetDebugInfo(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)),
                        func_index,
                        position,
                        isolate,
                    );
                }
            }
        }
        true
    }

    pub unsafe fn ClearBreakPointById(script: DirectHandle<Script>, breakpoint_id: i32) -> bool {
        if !Script::has_wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        let isolate = Isolate::Current();
        let breakpoint_infos = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Script::wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // If the array exists, it should not be empty.
        let breakpoint_infos_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        let mut i: u32 = 0;
        let e = breakpoint_infos_len;
        while i < e {
            'next: {
                let obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    isolate,
                );
                if IsUndefined(obj.internal_op_deref_const_1a7e3()) {
                    break 'next;
                }
                let breakpoint_info = internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPointInfo>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut breakpoint = DirectHandle::<BreakPoint>::new();
                if BreakPointInfo::GetBreakPointById(isolate, breakpoint_info, breakpoint_id)
                    .internal_ToHandle_T_const_282_87837(&raw mut breakpoint)
                {
                    return Self::ClearBreakPoint(
                        script,
                        BreakPointInfo::source_position(
                            breakpoint_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        breakpoint,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        false
    }

    /// Remove all set breakpoints.
    pub unsafe fn ClearAllBreakpoints(script: internal_Tagged_c3d49<Script, Tagged_HeapObject>) {
        Script::set_wasm_breakpoint_infos(
            script.op_arrow(),
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        SetBreakOnEntryFlag(script, false);
    }

    /// Helper functions that update the breakpoint info list.
    pub unsafe fn AddBreakpointToInfo(
        script: DirectHandle<Script>,
        position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) {
        let isolate = Isolate::Current();
        let breakpoint_infos: DirectHandle<FixedArray>;
        if Script::has_wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            breakpoint_infos = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
                Script::wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
        } else {
            breakpoint_infos = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    4,
                    allocation_type::kOld,
                    AllocationHint::new(),
                ),
            );
            Script::set_wasm_breakpoint_infos(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                breakpoint_infos.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            Debug::RecordWasmScriptWithBreakpoints(Isolate::debug(isolate), script);
        }
        let insert_pos = FindBreakpointInfoInsertPos(breakpoint_infos.internal_op_deref_const_6bcd5(), position);
        let breakpoint_infos_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        // If a BreakPointInfo object already exists for this position, add the new
        // breakpoint object and return.
        if insert_pos < breakpoint_infos_len as i32
            && GetBreakpointPos(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                insert_pos as u32,
            )) == position
        {
            let old_info = DirectHandle::<BreakPointInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        insert_pos as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            BreakPointInfo::SetBreakPoint(isolate, old_info, break_point);
            return;
        }
        // Enlarge break positions array if necessary.
        let need_realloc = !IsUndefined(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
            breakpoint_infos_len.wrapping_sub(1),
        ));
        let mut new_breakpoint_infos = breakpoint_infos;
        if need_realloc {
            new_breakpoint_infos = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    2u32.wrapping_mul(breakpoint_infos_len),
                    allocation_type::kOld,
                    AllocationHint::new(),
                ),
            );
            Script::set_wasm_breakpoint_infos(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                new_breakpoint_infos.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            // Copy over the entries [0, insert_pos).
            for i in 0..insert_pos {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    kDefaultMode,
                );
            }
        }
        // Move elements [insert_pos, ...] up by one.
        let mut i = (breakpoint_infos_len as i32).wrapping_sub(1);
        while i >= insert_pos {
            'next: {
                let entry = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                );
                if IsUndefined(entry) {
                    break 'next;
                }
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i.wrapping_add(1) as u32,
                    entry,
                    kDefaultMode,
                );
            }
            i = i.wrapping_sub(1);
        }
        // Generate new BreakpointInfo.
        let breakpoint_info = Factory::NewBreakPointInfo(Isolate::factory(isolate), position);
        BreakPointInfo::SetBreakPoint(isolate, breakpoint_info, break_point);
        // Now insert new position at insert_pos.
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            new_breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            insert_pos as u32,
            Tagged_Object::new_TaggedImpl_1_usize(breakpoint_info.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }

    pub unsafe fn GetPossibleBreakpoints(
        native_module: *const NativeModule,
        start: *const Location,
        end: *const Location,
        locations: *mut __Cr_vector_BreakLocation_10815,
    ) -> bool {
        let module = NativeModule::module(native_module);
        let functions = &raw const (*module).functions;
        if Location::GetLineNumber(start) != 0
            || Location::GetColumnNumber(start) < 0
            || (!Location::IsEmpty(end)
                && (Location::GetLineNumber(end) != 0
                    || Location::GetColumnNumber(end) < 0
                    || Location::GetColumnNumber(end) < Location::GetColumnNumber(start)))
        {
            return false;
        }
        // start_func_index, start_offset and end_func_index is inclusive.
        // end_offset is exclusive.
        // start_offset and end_offset are module-relative byte offsets.
        // We set strict to false because offsets may be between functions.
        let start_func_index = GetNearestWasmFunction(module, Location::GetColumnNumber(start) as u32);
        if start_func_index < 0 {
            return false;
        }
        let start_offset = Location::GetColumnNumber(start) as u32;
        let end_func_index: i32;
        let end_offset: u32;
        if Location::IsEmpty(end) {
            // Default: everything till the end of the Script.
            end_func_index = vector_WasmFunction::size(functions).wrapping_sub(1) as i32;
            end_offset = (*vector_WasmFunction::op_index_const(functions, end_func_index as usize)).code.end_offset();
        } else {
            // If end is specified: Use it and check for valid input.
            end_offset = Location::GetColumnNumber(end) as u32;
            end_func_index = GetNearestWasmFunction(module, end_offset);
        }
        if start_func_index == end_func_index
            && start_offset
                > (*vector_WasmFunction::op_index_const(functions, end_func_index as usize)).code.end_offset()
        {
            return false;
        }
        rt::local!(zone, Zone);
        Zone::ctor(zone, WasmEngine::allocator(GetWasmEngine()), c"GetPossibleBreakpoints".as_ptr());
        let _zone = rt::guard(zone);
        let module_start = NativeModule::wire_bytes(native_module).begin();
        let mut func_idx = start_func_index;
        while func_idx <= end_func_index {
            'next: {
                let func = vector_WasmFunction::op_index_const(functions, func_idx as usize);
                if (*func).code.length() == 0 {
                    break 'next;
                }
                let mut locals = BodyLocalDecls::new();
                rt::local!(iterator, BytecodeIterator);
                BytecodeIterator::ctor_BodyLocalDecls_ptr(
                    iterator,
                    module_start.offset((*func).code.offset() as isize),
                    module_start.offset((*func).code.end_offset() as isize),
                    &raw mut locals,
                    zone,
                );
                let _iterator = rt::guard(iterator);
                'outer: while BytecodeIterator::has_next(iterator) {
                    'next2: {
                        let total_offset =
                            (*func).code.offset().wrapping_add(Decoder::pc_offset(iterator as *const Decoder));
                        if total_offset >= end_offset {
                            break 'outer;
                        }
                        if total_offset < start_offset {
                            break 'next2;
                        }
                        if !WasmOpcodes::IsBreakable(BytecodeIterator::current(iterator)) {
                            break 'next2;
                        }
                        __Cr_vector_BreakLocation_10815::emplace_back_i32_u32_ref_BreakLocationType(
                            locations,
                            0,
                            total_offset,
                            kCommonBreakLocation,
                        );
                    }
                    BytecodeIterator::next(iterator);
                }
            }
            func_idx = func_idx.wrapping_add(1);
        }
        true
    }
}

pub unsafe fn CheckBreakPoint(
    isolate: *mut Isolate,
    break_point: DirectHandle<BreakPoint>,
    frame_id: StackFrameId,
) -> bool {
    // The condition of another break point at the same position might have
    // disabled the debugger (e.g. an embedder that dispatches `Debugger.disable`
    // synchronously from within the condition). Don't evaluate any further
    // conditions in that case, debug-evaluate requires an active debugger.
    if !Debug::is_active(Isolate::debug(isolate)) {
        return false;
    }
    if String_::length(
        BreakPoint::condition(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) == 0
    {
        return true;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let condition = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        BreakPoint::condition(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut result = DirectHandle::<Object>::new();
    // The Wasm engine doesn't perform any sort of inlining.
    let inlined_jsframe_index: i32 = 0;
    let throw_on_side_effect = false;
    if !DebugEvaluate::Local(isolate, frame_id, inlined_jsframe_index, condition, throw_on_side_effect, 0)
        .internal_ToHandle_T_const_282_87837(&raw mut result)
    {
        Isolate::clear_exception(isolate);
        return false;
    }
    Object::BooleanValue::<Isolate>(result.internal_op_deref_const_1a7e3(), isolate)
}

impl WasmScript {
    /// Return an empty handle if no breakpoint is hit at that location, or a
    /// FixedArray with all hit breakpoint objects.
    pub unsafe fn CheckBreakPoints(
        isolate: *mut Isolate,
        script: DirectHandle<Script>,
        position: i32,
        frame_id: StackFrameId,
    ) -> MaybeDirectHandle<FixedArray> {
        if !Script::has_wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        let breakpoint_infos = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Script::wasm_breakpoint_infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let insert_pos = FindBreakpointInfoInsertPos(breakpoint_infos.internal_op_deref_const_6bcd5(), position);
        if insert_pos
            >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )) as i32
        {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        let maybe_breakpoint_info = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                breakpoint_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                insert_pos as u32,
            ),
            isolate,
        );
        if IsUndefined(maybe_breakpoint_info.internal_op_deref_const_1a7e3()) {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        let breakpoint_info = internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPointInfo>(
            maybe_breakpoint_info,
            SourceLocation::CurrentIfDebug(),
        );
        if BreakPointInfo::source_position(breakpoint_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != position
        {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        let break_points = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                BreakPointInfo::break_points(breakpoint_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            ),
            isolate,
        );
        if !IsFixedArray(break_points.internal_op_deref_const_1a7e3()) {
            if !CheckBreakPoint(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPoint>(
                    break_points,
                    SourceLocation::CurrentIfDebug(),
                ),
                frame_id,
            ) {
                // A breakpoint that doesn't break mutes traps. (Rule enables the
                // "Never Pause Here" feature.)
                Debug::SetMutedWasmLocation(Isolate::debug(isolate), script, position);
                return MaybeDirectHandle::<FixedArray>::new();
            }
            // If breakpoint does fire, clear any prior muting behavior.
            Debug::ClearMutedLocation(Isolate::debug(isolate));
            let break_points_hit = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    1,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                0,
                break_points.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            return MaybeDirectHandle::<FixedArray>::new_T_259::<FixedArray>(break_points_hit);
        }
        let array = internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(
            break_points,
            SourceLocation::CurrentIfDebug(),
        );
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let break_points_hit = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                array_len,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut break_points_hit_count: u32 = 0;
        for i in 0..array_len {
            let break_point = DirectHandle::<BreakPoint>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPoint>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if CheckBreakPoint(isolate, break_point, frame_id) {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    break_points_hit_count,
                    Tagged_Object::new_TaggedImpl_1_usize(break_point.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                break_points_hit_count = break_points_hit_count.wrapping_add(1);
            }
        }
        if break_points_hit_count == 0 {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        FixedArray::RightTrim(
            break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            break_points_hit_count,
        );
        MaybeDirectHandle::<FixedArray>::new_T_259::<FixedArray>(break_points_hit)
    }
}

/// Side table storing information used to inspect Liftoff frames at runtime.
/// This table is only created on demand for debugging, so it is not optimized
/// for memory size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTable {
    pub num_locals_: i32,
    pub entries_: __Cr_vector_Entry_37bb5,
}

impl DebugSideTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Entry_37bb5::__Cr_dtor_d0f13(&raw mut (*this).entries_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTable_Entry {
    pub pc_offset_: i32,
    pub stack_height_: i32,
    /// Only store differences from the last entry, to keep the table small.
    pub changed_values_: __Cr_vector_Value_ee7f6,
}

impl rt::Destroy for DebugSideTable_Entry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTable_Entry) { DebugSideTable_Entry::dtor(this) }
}

impl DebugSideTable_Entry {
    #[inline]
    pub unsafe fn new_Entry_ref(p1: *mut Self) -> Self {
        Self {
            pc_offset_: (*p1).pc_offset_,
            stack_height_: (*p1).stack_height_,
            changed_values_: __Cr_vector_Value_ee7f6::__Cr_new_T_8c437(&raw mut (*p1).changed_values_),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Value_ee7f6::__Cr_dtor_6810b(&raw mut (*this).changed_values_); }
}

pub type DebugSideTable_Entry_Storage = i8;
impl DebugSideTable_Entry {
    pub const kConstant: DebugSideTable_Entry_Storage = 0;
    pub const kRegister: DebugSideTable_Entry_Storage = 1;
    pub const kStack: DebugSideTable_Entry_Storage = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTable_Entry_Value {
    pub index: i32,
    pub type_: ValueType,
    pub module: *const WasmModule,
    pub storage: DebugSideTable_Entry_Storage,
    /// if kind == kConstant
    pub i32_const: i32,
}

impl DebugSideTable_Entry_Value {
    /// if kind == kRegister
    #[inline(always)]
    pub unsafe fn reg_code(&self) -> *mut i32 { (&raw const *self as *mut u8).add(20) as *mut i32 }

    /// if kind == kStack
    #[inline(always)]
    pub unsafe fn stack_offset(&self) -> *mut i32 { (&raw const *self as *mut u8).add(20) as *mut i32 }
}

impl DebugSideTable_Entry_Value {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { index: 0, type_: ValueType::new(), module: std::ptr::null::<WasmModule>(), storage: 0, i32_const: 0 }
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).index != (*other).index {
            return false;
        }
        if !EquivalentTypes_WasmModule_ptr((*this).type_, (*other).type_, (*this).module, (*other).module) {
            return false;
        }
        if (*this).storage != (*other).storage {
            return false;
        }
        match (*this).storage {
            DebugSideTable_Entry::kConstant => return (*this).i32_const == (*other).i32_const,
            DebugSideTable_Entry::kRegister => return *(*this).reg_code() == *(*other).reg_code(),
            DebugSideTable_Entry::kStack => return *(*this).stack_offset() == *(*other).stack_offset(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { (*this).storage == DebugSideTable_Entry::kConstant }

    #[inline]
    pub unsafe fn is_register(this: *const Self) -> bool { (*this).storage == DebugSideTable_Entry::kRegister }
}

impl DebugSideTable_Entry {
    #[inline]
    pub unsafe fn new_i32(pc_offset: i32, stack_height: i32, changed_values: *mut __Cr_vector_Value_ee7f6) -> Self {
        Self {
            pc_offset_: pc_offset,
            stack_height_: stack_height,
            changed_values_: __Cr_vector_Value_ee7f6::__Cr_new_T_8c437(changed_values),
        }
    }

    /// Constructor for map lookups (only initializes the {pc_offset_}).
    #[inline]
    pub unsafe fn new(pc_offset: i32) -> Self {
        Self { pc_offset_: pc_offset, stack_height_: 0, changed_values_: __Cr_vector_Value_ee7f6::new() }
    }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { (*this).pc_offset_ }

    /// Stack height, including locals.
    #[inline]
    pub unsafe fn stack_height(this: *const Self) -> i32 { (*this).stack_height_ }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn changed_values(this: *const Self) -> base_Vector_d161b<DebugSideTable_Entry_Value> {
        base_VectorOf_T_256_0bc23::<DebugSideTable_Entry_Value>(&raw const (*this).changed_values_)
    }

    #[inline]
    pub unsafe fn FindChangedValue(this: *const Self, stack_index: i32) -> *const DebugSideTable_Entry_Value {
        let it = lower_bound_b631(
            __Cr_vector_Value_ee7f6::begin_const(&raw const (*this).changed_values_),
            __Cr_vector_Value_ee7f6::end_const(&raw const (*this).changed_values_),
            &raw const stack_index,
            DebugSideTable_Entry_FindChangedValue_Lambda { _empty: 0 },
        );
        if !__Cr_op_eq_T_T_1f82b::<DebugSideTable_Entry_Value>(
            it,
            __Cr_vector_Value_ee7f6::end_const(&raw const (*this).changed_values_),
        ) && (*it.op_arrow()).index == stack_index
        {
            it.op_deref()
        } else {
            std::ptr::null::<DebugSideTable_Entry_Value>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTable_Entry_FindChangedValue_Lambda {
    pub _empty: u8,
}

impl DebugSideTable_Entry_FindChangedValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, changed_value: *const DebugSideTable_Entry_Value, stack_index: i32) -> bool {
        (*changed_value).index < stack_index
    }
}

impl DebugSideTable {
    #[inline]
    pub unsafe fn new(num_locals: i32, entries: *mut __Cr_vector_Entry_37bb5) -> Self {
        Self { num_locals_: num_locals, entries_: __Cr_vector_Entry_37bb5::__Cr_new_T_8c437(entries) }
    }

    #[inline]
    pub unsafe fn GetEntry(this: *const Self, pc_offset: i32) -> *const DebugSideTable_Entry {
        let it = lower_bound_6232(
            __Cr_vector_Entry_37bb5::begin_const(&raw const (*this).entries_),
            __Cr_vector_Entry_37bb5::end_const(&raw const (*this).entries_),
            &rt::scoped(DebugSideTable_Entry::new(pc_offset)).0,
            DebugSideTable_EntryPositionLess { _empty: 0 },
        );
        if __Cr_op_eq_T_T_1f82b::<DebugSideTable_Entry>(
            it,
            __Cr_vector_Entry_37bb5::end_const(&raw const (*this).entries_),
        ) || DebugSideTable_Entry::pc_offset(it.op_arrow()) != pc_offset
        {
            return std::ptr::null::<DebugSideTable_Entry>();
        }
        it.op_deref()
    }

    #[inline]
    pub unsafe fn FindValue(
        this: *const Self,
        mut entry: *const DebugSideTable_Entry,
        stack_index: i32,
    ) -> *const DebugSideTable_Entry_Value {
        loop {
            let value = DebugSideTable_Entry::FindChangedValue(entry, stack_index);
            if !value.is_null() {
                // Check that the table was correctly minimized: If the previous stack
                // also had an entry for {stack_index}, it must be different.
                return value;
            }
            entry = entry.sub(1);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn entries(this: *const Self) -> iterator_range<__wrap_iter<*const DebugSideTable_Entry>> {
        make_iterator_range::<__wrap_iter<*const DebugSideTable_Entry>>(
            __Cr_vector_Entry_37bb5::begin_const(&raw const (*this).entries_),
            __Cr_vector_Entry_37bb5::end_const(&raw const (*this).entries_),
        )
    }

    #[inline]
    pub unsafe fn num_locals(this: *const Self) -> i32 { (*this).num_locals_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTable_EntryPositionLess {
    pub _empty: u8,
}

impl DebugSideTable_EntryPositionLess {
    #[inline]
    pub unsafe fn call(self, a: *const DebugSideTable_Entry, b: *const DebugSideTable_Entry) -> bool {
        DebugSideTable_Entry::pc_offset(a) < DebugSideTable_Entry::pc_offset(b)
    }
}

/// Debug info per NativeModule, created lazily on demand.
/// Implementation in {wasm-debug.cc} using PIMPL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo {
    pub impl_: unique_ptr_DebugInfoImpl,
}
