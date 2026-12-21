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
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::algorithm::{
    binary_search, lower_bound, lower_bound_with_comp, lower_bound_with_comp_2, sort_wrap_iter, unique,
};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{NewWithReadySemaphore, allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapDebugSideTable, UnorderedMapI32VectorI32, UnorderedMapPerIsolateDebugData, eq, eq_hash_const_iterator,
};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_lt, fatal, unreachable};
use crate::src::base::memory::{memory, read_unaligned_value, read_unaligned_value_i8};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::{UniqueArray, eq_span, unique_copy_of};
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_with_size};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{AllocationHint, AllocationType, MAX_INT, NO_ID, StackFrameId};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::algorithm::iter_swap_cached_debugging_code;
use crate::src::copies::lib::memory::make_unique_debug_info_impl;
use crate::src::debug::debug::{Debug, StepAction};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType, Location};
use crate::src::execution::frames::{FrameSummary, StackFrameIterator, WasmFrame, WasmFrameSummary};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::x64::frame_constants_x64::WasmDebugBreakFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::debug_objects::{BreakPoint, BreakPointInfo};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{HeapObject, is_fixed_array};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::printf;
use crate::src::wasm::baseline::liftoff_bailout_reasons::liftoff_bailout_reason_to_string;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation, generate_liftoff_debug_side_table,
};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder::{BodyLocalDecls, BytecodeIterator, FunctionBody};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::std_object_sizes::{content_size, content_size_map_2};
use crate::src::wasm::value_type::{ValueKind, ValueType, WASM_F32, WASM_F64, WASM_I32, WASM_I64, WASM_S128};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::OSR_TARGET_OFFSET;
use crate::src::wasm::wasm_engine::{get_wasm_code_manager, get_wasm_engine};
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule, get_containing_wasm_function, get_nearest_wasm_function};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmScript};
use crate::src::wasm::wasm_opcodes::{EXPR_RETURN, WasmOpcodes};
use crate::src::wasm::wasm_subtyping::equivalent_types_with_module2;
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::iterator::{iterator_range, make_iterator_range};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::vector_of_vector_2;
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::NULL_ADDRESS};

/// Side table storing information used to inspect Liftoff frames at runtime.
/// This table is only created on demand for debugging, so it is not optimized
/// for memory size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTable {
    pub num_locals: i32,
    pub entries: vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
}

impl DebugSideTable {
    #[inline]
    pub unsafe fn destroy(&self) { self.entries.destroy_2(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTableEntry {
    pub pc_offset: i32,
    pub stack_height: i32,
    /// Only store differences from the last entry, to keep the table small.
    pub changed_values: vector<EntryValue, allocator<EntryValue>>,
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryStorage {
    Constant,
    Register,
    Stack,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryValue {
    pub index: i32,
    pub type_: ValueType,
    pub module: Ptr<WasmModule>,
    pub storage: EntryStorage,
    /// if kind == kConstant
    pub i32_const: i32,
}

impl EntryValue {
    /// if kind == Register
    #[inline(always)]
    pub unsafe fn reg_code(&self) -> Ptr<i32> { Ptr::new(&raw const self.i32_const as *mut i32) }

    /// if kind == kStack
    #[inline(always)]
    pub unsafe fn stack_offset(&self) -> Ptr<i32> { Ptr::new(&raw const self.i32_const as *mut i32) }
}

impl EntryValue {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.index != other.index {
            return false;
        }
        if !equivalent_types_with_module2(self.type_, other.type_, self.module, other.module) {
            return false;
        }
        if self.storage != other.storage {
            return false;
        }
        match self.storage {
            EntryStorage::Constant => self.i32_const == other.i32_const,
            EntryStorage::Register => *self.reg_code() == *other.reg_code(),
            EntryStorage::Stack => *self.stack_offset() == *other.stack_offset(),
        }
    }

    #[inline]
    pub unsafe fn is_constant(&self) -> bool { matches!(self.storage, EntryStorage::Constant) }

    #[inline]
    pub unsafe fn is_register(&self) -> bool { matches!(self.storage, EntryStorage::Register) }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { index: 0, type_: ValueType::new(), module: Ptr::null(), storage: EntryStorage::Constant, i32_const: 0 }
    }
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn with_stack_height(
        pc_offset: i32,
        stack_height: i32,
        changed_values: Ptr<vector<EntryValue, allocator<EntryValue>>>,
    ) -> Self {
        Self { pc_offset, stack_height, changed_values: vector::new_move(changed_values) }
    }

    /// Constructor for map lookups (only initializes the {pc_offset}).
    #[inline]
    pub unsafe fn new(pc_offset: i32) -> Self { Self { pc_offset, stack_height: 0, changed_values: vector::new() } }

    #[inline]
    pub unsafe fn pc_offset(&self) -> i32 { self.pc_offset }

    /// Stack height, including locals.
    #[inline]
    pub unsafe fn stack_height(&self) -> i32 { self.stack_height }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn changed_values(&self) -> Vector<EntryValue> { vector_of_vector_2(self.changed_values.p()) }

    #[inline]
    pub unsafe fn find_changed_value(&self, stack_index: i32) -> Ptr<EntryValue> {
        rt::dcheck!(self.stack_height > stack_index);
        let it = lower_bound_with_comp_2(
            self.changed_values.begin(),
            self.changed_values.end(),
            stack_index.p(),
            |changed_value: Ptr<EntryValue>, stack_index: i32| changed_value.index < stack_index,
        );
        if !eq_wrap_iter(it, self.changed_values.end()) && it.index == stack_index { it.deref() } else { Ptr::null() }
    }
}

impl rt::Destroy for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTableEntry) { DebugSideTableEntry::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPositionLess {
    pub _empty: u8,
}

impl EntryPositionLess {
    #[inline]
    pub unsafe fn call(self, a: Ptr<DebugSideTableEntry>, b: Ptr<DebugSideTableEntry>) -> bool {
        a.pc_offset() < b.pc_offset()
    }
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            pc_offset: other.pc_offset,
            stack_height: other.stack_height,
            changed_values: vector::new_move(other.changed_values.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.changed_values.destroy(); }
}

impl DebugSideTable {
    #[inline]
    // DCHECK(std::is_sorted(entries.begin(), entries.end(), EntryPositionLess{}));
    pub unsafe fn new(
        num_locals: i32,
        entries: Ptr<vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>>,
    ) -> Self {
        Self { num_locals, entries: vector::new_move(entries) }
    }

    #[inline]
    pub unsafe fn get_entry(&self, pc_offset: i32) -> Ptr<DebugSideTableEntry> {
        let it = lower_bound_with_comp(
            self.entries.begin(),
            self.entries.end(),
            Ptr::to(&mut rt::scoped(DebugSideTableEntry::new(pc_offset)).0),
            EntryPositionLess { _empty: 0 },
        );
        if eq_wrap_iter(it, self.entries.end()) || it.pc_offset() != pc_offset {
            return Ptr::null();
        }
        // DCHECK_LE(num_locals, it->stack_height());
        it.deref()
    }

    #[inline]
    pub unsafe fn find_value(&self, mut entry: Ptr<DebugSideTableEntry>, stack_index: i32) -> Ptr<EntryValue> {
        loop {
            let value = entry.find_changed_value(stack_index);
            if !value.is_null() {
                // Check that the table was correctly minimized: If the previous stack
                // also had an entry for {stack_index}, it must be different.
                // DCHECK(entry == &entries.front() || (entry - 1)->stack_height() <= stack_index || *find_value(entry - 1,
                //     stack_index) != *value);
                return value;
            }
            // DCHECK_NE(&entries.front(), entry);
            entry = entry.sub(1);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn entries(&self) -> iterator_range<__wrap_iter<Ptr<DebugSideTableEntry>>> {
        make_iterator_range(self.entries.begin(), self.entries.end())
    }

    #[inline]
    pub unsafe fn num_locals(&self) -> i32 { self.num_locals }
}

rt::forward!(DebugSideTableEntry as NewWithZone<Ptr<DebugSideTableEntry>, false, (), (), (), false>: new(other: Ptr<DebugSideTableEntry>) -> Self = Self::new_move);
rt::forward!(EntryValue as New: new() -> Self = Self::new);
rt::forward!(DebugSideTable as NewWithReadySemaphore<i32, vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>>: new(num_locals: i32, entries: Ptr<vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>>) -> Self = Self::new);

/// Debug info per NativeModule, created lazily on demand.
/// Implementation in {wasm-debug.cc} using PIMPL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo {
    pub impl_: unique_ptr<DebugInfoImpl, default_delete<DebugInfoImpl>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReturnLocation {
    AfterBreakpoint,
    AfterWasmCall,
}

pub unsafe fn find_new_pc(
    frame: Ptr<WasmFrame>,
    wasm_code: Ptr<WasmCode>,
    byte_offset: i32,
    return_location: ReturnLocation,
) -> usize {
    let new_pos_table = wasm_code.source_positions();
    rt::dcheck!(0 <= byte_offset);
    // Find the size of the call instruction by computing the distance from the
    // source position entry to the return address.
    let old_code = frame.wasm_code();
    let pc_offset = frame.pc().wrapping_sub(old_code.instruction_start()) as i32;
    let old_pos_table = old_code.source_positions();
    let mut call_offset: i32 = -1;
    rt::local!(
        old_it = SourcePositionTableIterator::construct_with_bytes(
            old_pos_table,
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry
        )
    );
    while !old_it.done() && old_it.code_offset() < pc_offset {
        call_offset = old_it.code_offset();
        old_it.advance();
    }
    rt::dcheck!(0 <= call_offset);
    let call_instruction_size = pc_offset.wrapping_sub(call_offset);
    // If {return_location == AfterBreakpoint}, we want to skip the breakpoint
    // preamble/handler and resume at the first instruction representing the Wasm
    // statement. Thus, we find the first code offset marked as a statement.
    if matches!(return_location, ReturnLocation::AfterBreakpoint) {
        rt::local!(
            it = SourcePositionTableIterator::construct_with_bytes(
                new_pos_table,
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        loop {
            check!(!it.done(), c"!it.done()");
            if it.source_position().script_offset() == byte_offset {
                break;
            }
            it.advance();
        }
        while !it.is_statement() {
            it.advance();
            check!(!it.done(), c"!it.done()");
        }
        rt::dcheck!(byte_offset == it.source_position().script_offset());
        return wasm_code
            .instruction_start()
            .wrapping_add(it.code_offset() as usize)
            .wrapping_add(call_instruction_size as usize);
    }
    // If {return_location == AfterWasmCall}, the frame is waiting for a call or
    // trap to return. Multiple calls or Out-Of-Line (OOL) traps can be emitted
    // for the same bytecode offset. Because the only source position difference
    // between {old_code} and {new_code} is whether a breakpoint is emitted at the
    // start of each instruction (before any calls or OOL traps for that
    // instruction), the number of matching entries *after* {call_offset} is
    // identical in both tables.
    rt::dcheck!(matches!(return_location, ReturnLocation::AfterWasmCall));
    let mut remaining_matches: usize = 0;
    while !old_it.done() {
        if old_it.source_position().script_offset() == byte_offset {
            remaining_matches = remaining_matches.wrapping_add(1);
        }
        old_it.advance();
    }
    rt::object!(SmallVector<i32, 4>, matching_offsets = <SmallVector<i32, 4>>::construct());
    {
        rt::local!(
            it = SourcePositionTableIterator::construct_with_bytes(
                new_pos_table,
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        while !it.done() {
            if it.source_position().script_offset() == byte_offset {
                matching_offsets.push_back(it.code_offset());
            }
            it.advance();
        }
    }
    check_lt!(remaining_matches, matching_offsets.size(), c"remaining_matches < matching_offsets.size()");
    let code_offset =
        *matching_offsets.index_mut(matching_offsets.size().wrapping_sub(1).wrapping_sub(remaining_matches));
    wasm_code.instruction_start().wrapping_add(code_offset as usize).wrapping_add(call_instruction_size as usize)
}

impl DebugSideTable {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            print_str(print_str(os, c"Debug side table (".p()).shl_i32(self.num_locals), c" locals, ".p())
                .shl_usize(self.entries.size()),
            c" entries):\n".p(),
        );
        for entry in rt::each(self.entries.begin().__i, self.entries.end().__i) {
            entry.print(os);
        }
        print_str(os, c"\n".p());
    }
}

impl DebugSideTableEntry {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            print_str(
                print___iom_t6(os, setw(6)).shl_2(Some(hex_plain)).shl_i32(self.pc_offset).shl_2(Some(dec_plain)),
                c" stack height ".p(),
            )
            .shl_i32(self.stack_height),
            c" [".p(),
        );
        for value in rt::each(self.changed_values.begin().__i, self.changed_values.end().__i) {
            {
                let a = print_str(os, c" ".p());
                rt::object!(string, t = value.type_.name());
                print_str(print_string(a, t), c":".p());
            }
            match value.storage {
                EntryStorage::Constant => {
                    print_str(os, c"const#".p()).shl_i32(value.i32_const);
                }
                EntryStorage::Register => {
                    print_str(os, c"reg#".p()).shl_i32(*value.reg_code());
                }
                EntryStorage::Stack => {
                    print_str(os, c"stack#".p()).shl_i32(*value.stack_offset());
                }
            }
        }
        print_str(os, c" ]\n".p());
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize { content_size(self.changed_values.p()) }
}

impl DebugSideTable {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>().wrapping_add(content_size(self.entries.p()));
        for entry in rt::each(self.entries.begin().__i, self.entries.end().__i) {
            result = result.wrapping_add(entry.estimate_current_memory_consumption());
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl {
    pub native_module: Ptr<NativeModule>,
    pub debug_side_tables_mutex: Mutex,
    /// DebugSideTable per code object, lazily initialized.
    pub debug_side_tables: UnorderedMapDebugSideTable,
    /// {mutex} protects all fields below.
    pub mutex: Mutex,
    pub cached_debugging_code: vector<CachedDebuggingCode, allocator<CachedDebuggingCode>>,
    /// Isolate-specific data.
    pub per_isolate_data: UnorderedMapPerIsolateDebugData,
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.per_isolate_data.destroy();
        self.cached_debugging_code.destroy_2();
        self.mutex.destroy();
        self.debug_side_tables.destroy();
        self.debug_side_tables_mutex.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameInspectionScope {
    pub wasm_code_ref_scope: WasmCodeRefScope,
    pub code: Ptr<WasmCode>,
    pub pc_offset: i32,
    pub debug_side_table: Ptr<DebugSideTable>,
    pub debug_side_table_entry: Ptr<DebugSideTableEntry>,
}

impl FrameInspectionScope {
    #[inline]
    pub unsafe fn construct(&self, debug_info: Ptr<DebugInfoImpl>, pc: usize, isolate: Ptr<Isolate>) {
        self.wasm_code_ref_scope.construct();
        self.m().code = get_wasm_code_manager().lookup_code_isolate(isolate, pc);
        self.m().pc_offset = pc.wrapping_sub(self.code.instruction_start()) as i32;
        self.m().debug_side_table =
            if self.code.is_inspectable() { debug_info.get_debug_side_table(self.code) } else { Ptr::null() };
        self.m().debug_side_table_entry = if !self.debug_side_table.is_null() {
            self.debug_side_table.get_entry(self.pc_offset)
        } else {
            Ptr::null()
        };
        rt::dcheck!(!self.code.is_inspectable() || !self.debug_side_table_entry.is_null());
    }

    #[inline]
    pub unsafe fn is_inspectable(&self) -> bool { !self.debug_side_table_entry.is_null() }
}

impl rt::Destroy for FrameInspectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameInspectionScope) { FrameInspectionScope::destroy(&*this) }
}

/// Isolate-specific data, for debugging modules that are shared by multiple
/// isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateDebugData {
    /// Keeps track of the currently set breakpoints (by offset within that
    /// function).
    pub breakpoints_per_function: UnorderedMapI32VectorI32,
    /// Store the frame ID when stepping, to avoid overwriting that frame when
    /// setting or removing a breakpoint.
    pub stepping_frame: StackFrameId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedDebuggingCode {
    pub func_index: i32,
    pub breakpoint_offsets: UniqueArray<i32>,
    pub dead_breakpoints: UniqueArray<i32>,
    pub code: Ptr<WasmCode>,
}

impl rt::Destroy for CachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut CachedDebuggingCode) { CachedDebuggingCode::destroy(&*this) }
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn construct(&self, native_module: Ptr<NativeModule>) {
        self.m().native_module = native_module;
        self.debug_side_tables_mutex.construct();
        self.m().debug_side_tables = UnorderedMapDebugSideTable::new();
        self.mutex.construct();
        self.m().cached_debugging_code = vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::new();
        self.m().per_isolate_data = UnorderedMapPerIsolateDebugData::new();
    }

    #[inline]
    pub unsafe fn get_num_locals(&self, pc: usize, isolate: Ptr<Isolate>) -> i32 {
        rt::object!(scope = FrameInspectionScope::construct(self.p(), pc, isolate));
        if !scope.is_inspectable() {
            return 0;
        }
        scope.debug_side_table.num_locals()
    }

    #[inline]
    pub unsafe fn get_local_value(
        &self,
        local: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: Ptr<Isolate>,
    ) -> WasmValue {
        rt::object!(scope = FrameInspectionScope::construct(self.p(), pc, isolate));
        self.get_value(scope.debug_side_table, scope.debug_side_table_entry, local, fp, debug_break_fp, isolate)
    }

    #[inline]
    pub unsafe fn get_stack_depth(&self, pc: usize, isolate: Ptr<Isolate>) -> i32 {
        rt::object!(scope = FrameInspectionScope::construct(self.p(), pc, isolate));
        if !scope.is_inspectable() {
            return 0;
        }
        let num_locals = scope.debug_side_table.num_locals();
        let stack_height = scope.debug_side_table_entry.stack_height();
        stack_height.wrapping_sub(num_locals)
    }

    #[inline]
    pub unsafe fn get_stack_value(
        &self,
        index: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: Ptr<Isolate>,
    ) -> WasmValue {
        rt::object!(scope = FrameInspectionScope::construct(self.p(), pc, isolate));
        let num_locals = scope.debug_side_table.num_locals();
        let value_count = scope.debug_side_table_entry.stack_height();
        if num_locals.wrapping_add(index) >= value_count {
            return WasmValue::new();
        }
        self.get_value(
            scope.debug_side_table,
            scope.debug_side_table_entry,
            num_locals.wrapping_add(index),
            fp,
            debug_break_fp,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn get_function_at_address(&self, pc: usize, isolate: Ptr<Isolate>) -> Ptr<WasmFunction> {
        rt::object!(scope = FrameInspectionScope::construct(self.p(), pc, isolate));
        let module = self.native_module.module();
        module.functions.index(scope.code.index() as usize)
    }

    /// If the frame position is not in the list of breakpoints, return that
    /// position. Return 0 otherwise.
    /// This is used to generate a "dead breakpoint" in Liftoff, which is necessary
    /// for OSR to find the correct return address.
    #[inline]
    pub unsafe fn dead_breakpoint(&self, frame: Ptr<WasmFrame>, breakpoints: Vector<i32>) -> i32 {
        let summary: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            *t.as_wasm()
        };
        let func_index = summary.function_index() as i32;
        let function = self.native_module.module().functions.index(func_index as usize);
        let offset = summary.source_position().wrapping_sub(function.code.offset() as i32);
        if binary_search(breakpoints.begin(), breakpoints.end(), offset.p()) {
            return 0;
        }
        offset
    }

    /// Find the dead breakpoints (see above) for all Wasm frames of the given
    /// function that are currently paused at a breakpoint.
    #[inline]
    pub unsafe fn dead_breakpoints(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        func_index: i32,
        breakpoints: Vector<i32>,
        isolate: Ptr<Isolate>,
    ) {
        let isolate_it = self.per_isolate_data.find_mut_3(isolate.p());
        let stepping_frame: StackFrameId =
            if eq(isolate_it, self.per_isolate_data.end_mut()) { NO_ID } else { isolate_it.second.stepping_frame };
        *ret.m() = vector::new();
        let _dead_breakpoints = rt::guard(ret);
        {
            rt::local!(it = StackFrameIterator::construct(isolate));
            while !it.done() {
                'next: {
                    if !it.frame().is_wasm_debug_break() {
                        break 'next;
                    }
                    let at_trap = it.frame().lookup_code().builtin_id() == builtin::WasmTrapHandlerThrowTrap;
                    it.advance();
                    check!(!it.done(), c"!it.done()");
                    // Frames paused at a trap (rather than a breakpoint) are patched using
                    // AfterWasmCall and do not need a dead breakpoint; skip the underlying
                    // Wasm frame.
                    if at_trap {
                        break 'next;
                    }
                    if !it.frame().is_wasm() {
                        break 'next;
                    }
                    let wasm_frame = WasmFrame::cast(it.frame());
                    if wasm_frame.id() == stepping_frame {
                        break 'next;
                    }
                    if wasm_frame.native_module() != self.native_module {
                        break 'next;
                    }
                    let code = wasm_frame.wasm_code();
                    if !code.is_liftoff()
                        || code.index() != func_index
                        || matches!(code.for_debugging(), ForDebugging::NotForDebugging)
                    {
                        break 'next;
                    }
                    let offset = self.dead_breakpoint(wasm_frame, breakpoints);
                    if offset != 0 {
                        ret.push_back_copy(offset);
                    }
                }
                it.advance();
            }
        }
        sort_wrap_iter(ret.begin_mut(), ret.end_mut());
        ret.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(ret.begin_mut(), ret.end_mut())),
            __wrap_iter::from_ptr(ret.end_mut()),
        );
        core::mem::forget(_dead_breakpoints);
    }

    #[inline]
    pub unsafe fn recompile_liftoff_with_breakpoints(
        &self,
        func_index: i32,
        offsets: Vector<i32>,
        dead_breakpoints: Vector<i32>,
    ) -> Ptr<WasmCode> {
        // DCHECK(!v8_flags.wasm_jitless);
        let for_debugging: ForDebugging = if offsets.size() == 1 && *offsets.index(0) == 0 {
            ForDebugging::ForStepping
        } else {
            ForDebugging::WithBreakpoints
        };
        // Check the cache first.
        let begin = self.cached_debugging_code.begin_mut();
        let it = begin;
        let end = self.cached_debugging_code.end_mut();
        while !eq_wrap_iter(it, end) {
            if it.func_index == func_index
                && eq_span(it.breakpoint_offsets.p(), span::from_value(offsets))
                && eq_span(it.dead_breakpoints.p(), span::from_value(dead_breakpoints))
            {
                // Rotate the cache entry to the front (for LRU).
                while !eq_wrap_iter(it, begin) {
                    iter_swap_cached_debugging_code(it, it.sub(1));
                    it.dec();
                }
                if matches!(for_debugging, ForDebugging::WithBreakpoints) {
                    // Re-install the code, in case it was replaced in the meantime.
                    self.native_module.reinstall_debug_code(it.code);
                }
                return it.code;
            }
            it.inc();
        }
        // Recompile the function with Liftoff, setting the new breakpoints.
        // Not thread-safe. The caller is responsible for locking {mutex}.
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(self.native_module));
        let function = env.module.functions.index(func_index as usize);
        let wire_bytes = self.native_module.wire_bytes();
        let body = FunctionBody::new(
            function.sig,
            function.code.offset(),
            wire_bytes.begin().offset(function.code.offset() as isize),
            wire_bytes.begin().offset(function.code.end_offset() as isize),
        );
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_sidetable = unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::new());
        // Debug side tables for stepping are generated lazily.
        let generate_debug_sidetable = matches!(for_debugging, ForDebugging::WithBreakpoints);
        rt::object!(
            WasmCompilationResult,
            result = execute_liftoff_compilation(
                env.p(),
                body.p(),
                Ptr::to(&mut LiftoffOptions {
                    func_index,
                    for_debugging,
                    counter_updates: self.native_module.counter_updates(),
                    detected_features: Ptr::null(),
                    breakpoints: offsets,
                    dead_breakpoints,
                    debug_sidetable: if generate_debug_sidetable { debug_sidetable.p() } else { Ptr::null() },
                    max_steps: Ptr::null(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                })
            )
        );
        // Liftoff compilation failure is a FATAL error. We rely on complete Liftoff
        // support for debugging.
        if !result.succeeded() {
            fatal!(c"Liftoff compilation failed: %s".p(), liftoff_bailout_reason_to_string(result.bailout_reason));
        }
        // DCHECK_EQ(generate_debug_sidetable, debug_sidetable != nullptr);
        // DCHECK_NULL(result.assumptions);
        let mut new_code = self.native_module.publish_code(self.native_module.add_compiled_code(result));
        rt::dcheck!(new_code.is_inspectable());
        if generate_debug_sidetable {
            let _lock = rt::scoped(MutexGuard::new(self.debug_side_tables_mutex.p()));
            // DCHECK_EQ(0, debug_side_tables.count(new_code));
            self.debug_side_tables.emplace_wasm_code(new_code.p(), debug_sidetable.p());
        }
        // Insert new code into the cache. Insert before existing elements for LRU.
        {
            let a = __wrap_iter::from_ptr(self.cached_debugging_code.begin_mut());
            rt::temp!(t, UniqueArray<i32>);
            rt::temp!(t_2, UniqueArray<i32>);
            rt::temp!(t_3, CachedDebuggingCode);
            let v = t_3.p();
            v.m().func_index = func_index;
            unique_copy_of(t.p(), offsets);
            v.breakpoint_offsets.construct_2(t.live());
            unique_copy_of(t_2.p(), dead_breakpoints);
            v.dead_breakpoints.construct_2(t_2.live());
            v.m().code = new_code;
            self.cached_debugging_code.insert(a, t_3.live());
        }
        // Increase the ref count (for the cache entry).
        new_code.inc_ref();
        // Remove exceeding element.
        if self.cached_debugging_code.size() > Self::MAX_CACHED_DEBUGGING_CODE {
            // Put the code in the surrounding CodeRefScope to delay deletion until
            // after the mutex is released.
            WasmCodeRefScope::add_ref(self.cached_debugging_code.back_mut().code);
            self.cached_debugging_code.back_mut().code.dec_ref_on_live_code();
            self.cached_debugging_code.pop_back_2();
        }
        // DCHECK_GE(MAX_CACHED_DEBUGGING_CODE, cached_debugging_code.size());
        new_code
    }

    #[inline]
    pub unsafe fn set_breakpoint(&self, func_index: i32, offset: i32, isolate: Ptr<Isolate>) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        // Hold the mutex while modifying breakpoints, to ensure consistency when
        // multiple isolates set/remove breakpoints at the same time.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // offset == 0 indicates flooding and should not happen here.
        rt::dcheck!(0 != offset);
        // Get the set of previously set breakpoints, to check later whether a new
        // breakpoint was actually added.
        rt::object!(vector<i32, allocator<i32>>, mut all_breakpoints = self.find_all_breakpoints(func_index));
        let isolate_data = self.per_isolate_data.index_copy(isolate.p());
        let breakpoints = isolate_data.breakpoints_per_function.index_copy(func_index.p());
        let mut insertion_point = lower_bound(breakpoints.begin_mut(), breakpoints.end_mut(), offset.p());
        if !eq_wrap_iter(insertion_point, breakpoints.end_mut()) && *insertion_point.deref() == offset {
            // The breakpoint is already set for this isolate.
            return;
        }
        breakpoints.insert_copy(__wrap_iter::from_ptr(insertion_point), offset.p());
        // DCHECK(std::is_sorted(all_breakpoints.begin(), all_breakpoints.end()));
        // Find the insertion position within {all_breakpoints}.
        insertion_point = lower_bound(all_breakpoints.begin_mut(), all_breakpoints.end_mut(), offset.p());
        let breakpoint_exists =
            !eq_wrap_iter(insertion_point, all_breakpoints.end_mut()) && *insertion_point.deref() == offset;
        if !breakpoint_exists {
            all_breakpoints.insert_copy(__wrap_iter::from_ptr(insertion_point), offset.p());
        }
        rt::object!(vector<i32, allocator<i32>>, mut dead_breakpoints = self.dead_breakpoints(func_index, vector_of(all_breakpoints.p()).to_vector(), isolate));
        let new_code = self.recompile_liftoff_with_breakpoints(
            func_index,
            vector_of(all_breakpoints.p()).to_vector(),
            vector_of(dead_breakpoints.p()).to_vector(),
        );
        self.update_return_addresses(isolate, new_code, isolate_data.stepping_frame);
    }

    #[inline]
    pub unsafe fn find_all_breakpoints(&self, ret: Ptr<vector<i32, allocator<i32>>>, func_index: i32) {
        rt::object!(breakpoints = SetI32AllocatorI32::construct());
        let begin = self.per_isolate_data.begin_mut();
        let end = self.per_isolate_data.end_mut();
        while !eq(begin, end) {
            'next: {
                let data = begin.deref();
                let it = data.second.breakpoints_per_function.find_mut_3(func_index.p());
                if eq(it, data.second.breakpoints_per_function.end_mut()) {
                    break 'next;
                }
                let range = it.second.p();
                for offset in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    breakpoints.insert_copy(offset.p());
                }
            }
            begin.inc();
        }
        *ret.m() = vector::with_first_first_2(breakpoints.begin_mut_2(), breakpoints.end_mut_2());
    }

    #[inline]
    pub unsafe fn update_breakpoints(
        &self,
        func_index: i32,
        breakpoints: Vector<i32>,
        isolate: Ptr<Isolate>,
        stepping_frame: StackFrameId,
        dead_breakpoints: Vector<i32>,
    ) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        let new_code = self.recompile_liftoff_with_breakpoints(func_index, breakpoints.to_vector(), dead_breakpoints);
        self.update_return_addresses(isolate, new_code, stepping_frame);
    }

    #[inline]
    pub unsafe fn flood_with_breakpoints(&self, frame: Ptr<WasmFrame>, return_location: ReturnLocation) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        // 0 is an invalid offset used to indicate flooding.
        rt::dcheck!(frame.wasm_code().is_liftoff());
        // Generate an additional source position for the current byte offset.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let new_code: Ptr<WasmCode> = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            self.recompile_liftoff_with_breakpoints(
                t.as_wasm().function_index() as i32,
                array_vector::<_, 1>(FLOODING_BREAKPOINTS.p()),
                Vector::new(),
            )
        };
        self.update_return_address(frame, new_code, return_location);
        self.per_isolate_data.index(Ptr::to(&mut frame.isolate())).m().stepping_frame = frame.id();
    }
}

/// 0 is an invalid offset used to indicate flooding.
pub static FLOODING_BREAKPOINTS: rt::Const<[i32; 1]> = rt::Const::new(rt::zeroed());

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn is_frame_blackboxed(&self, frame: Ptr<WasmFrame>) -> bool {
        let native_module = frame.native_module();
        let summary: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            *t.as_wasm()
        };
        let func_index = summary.function_index() as i32;
        let func_code = native_module.module().functions.index(func_index as usize).code;
        let isolate = frame.isolate();
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, Script, _, Tagged<Script>>(frame.script()), isolate);
        isolate.debug().is_function_blackboxed(script, func_code.offset() as i32, func_code.end_offset() as i32)
    }

    #[inline]
    pub unsafe fn prepare_step(&self, frame: Ptr<WasmFrame>) -> bool {
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let code = frame.wasm_code();
        if !code.is_liftoff() {
            // Cannot step in TurboFan code.
            return false;
        }
        if self.is_at_return(frame) {
            // Will return after this step.
            return false;
        }
        // Check if the frame is paused at a WasmDebugBreak builtin call, or waiting
        // for a call/trap to return.
        rt::local!(it = StackFrameIterator::construct(frame.isolate()));
        let mut last_builtin = builtin::NoBuiltinId;
        while !it.done() {
            if it.frame().id() == frame.id() {
                break;
            }
            last_builtin = if it.frame().is_wasm_debug_break() {
                it.frame().lookup_code().builtin_id()
            } else {
                builtin::NoBuiltinId
            };
            it.advance();
        }
        let return_location: ReturnLocation = if last_builtin == builtin::WasmDebugBreak {
            ReturnLocation::AfterBreakpoint
        } else {
            ReturnLocation::AfterWasmCall
        };
        self.flood_with_breakpoints(frame, return_location);
        true
    }

    #[inline]
    pub unsafe fn prepare_step_out_to(&self, frame: Ptr<WasmFrame>) {
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let code = frame.wasm_code();
        if !code.is_liftoff() {
            // Cannot step out to TurboFan code.
            return;
        }
        self.flood_with_breakpoints(frame, ReturnLocation::AfterWasmCall);
    }

    #[inline]
    pub unsafe fn clear_stepping(&self, frame: Ptr<WasmFrame>) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let code = frame.wasm_code();
        if !matches!(code.for_debugging(), ForDebugging::ForStepping) {
            return;
        }
        let func_index = code.index();
        rt::object!(vector<i32, allocator<i32>>, mut breakpoints = self.find_all_breakpoints(func_index));
        let mut dead_breakpoint = self.dead_breakpoint(frame, vector_of(breakpoints.p()).to_vector());
        let dead_breakpoints: Vector<i32> = if dead_breakpoint == 0 {
            Vector::<i32>::new()
        } else {
            vector_of_with_size(dead_breakpoint.p(), 1).to_vector()
        };
        let new_code = self.recompile_liftoff_with_breakpoints(
            func_index,
            vector_of(breakpoints.p()).to_vector(),
            dead_breakpoints,
        );
        self.update_return_address(frame, new_code, ReturnLocation::AfterBreakpoint);
    }

    #[inline]
    pub unsafe fn clear_stepping_isolate(&self, isolate: Ptr<Isolate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.per_isolate_data.find_mut_3(isolate.p());
        if !eq(it, self.per_isolate_data.end_mut()) {
            it.m().second.stepping_frame = NO_ID;
        }
    }

    #[inline]
    pub unsafe fn is_stepping(&self, frame: Ptr<WasmFrame>) -> bool {
        let isolate = frame.isolate();
        if matches!(isolate.debug().last_step_action(), StepAction::StepInto)
            || isolate.debug().break_on_next_function_call()
            || isolate.debug().scheduled_break_on_function_call()
        {
            return true;
        }
        if matches!(isolate.debug().last_step_action(), StepAction::StepNone) {
            return false;
        }
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.per_isolate_data.find_mut_3(isolate.p());
        !eq(it, self.per_isolate_data.end_mut()) && it.second.stepping_frame == frame.id()
    }

    #[inline]
    pub unsafe fn remove_breakpoint(&self, func_index: i32, position: i32, isolate: Ptr<Isolate>) {
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        // Hold the mutex while modifying breakpoints, to ensure consistency when
        // multiple isolates set/remove breakpoints at the same time.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let function = self.native_module.module().functions.index(func_index as usize);
        let offset = position.wrapping_sub(function.code.offset() as i32);
        let isolate_data = self.per_isolate_data.index_copy(isolate.p());
        let breakpoints = isolate_data.breakpoints_per_function.index_copy(func_index.p());
        rt::dcheck!(0 < offset);
        let insertion_point = lower_bound(breakpoints.begin_mut(), breakpoints.end_mut(), offset.p());
        if eq_wrap_iter(insertion_point, breakpoints.end_mut()) {
            return;
        }
        if *insertion_point.deref() != offset {
            return;
        }
        breakpoints.erase_ptr(__wrap_iter::from_ptr(insertion_point));
        rt::object!(vector<i32, allocator<i32>>, mut remaining = self.find_all_breakpoints(func_index));
        // If the breakpoint is still set in another isolate, don't remove it.
        // DCHECK(std::is_sorted(remaining.begin(), remaining.end()));
        if binary_search(remaining.begin_mut(), remaining.end_mut(), offset.p()) {
            return;
        }
        rt::object!(vector<i32, allocator<i32>>, mut dead_breakpoints = self.dead_breakpoints(func_index, vector_of(remaining.p()).to_vector(), isolate));
        self.update_breakpoints(
            func_index,
            vector_of(remaining.p()),
            isolate,
            isolate_data.stepping_frame,
            vector_of(dead_breakpoints.p()).to_vector(),
        );
    }

    #[inline]
    pub unsafe fn remove_debug_side_tables(&self, codes: Vector<Ptr<WasmCode>>) {
        let _guard = rt::scoped(MutexGuard::new(self.debug_side_tables_mutex.p()));
        for code in rt::values(codes.begin(), codes.end()) {
            self.debug_side_tables.erase_value(code.p());
        }
    }

    #[inline]
    pub unsafe fn get_debug_side_table_if_exists(&self, code: Ptr<WasmCode>) -> Ptr<DebugSideTable> {
        let _guard = rt::scoped(MutexGuard::new(self.debug_side_tables_mutex.p()));
        let it = self.debug_side_tables.find(code.p());
        if eq_hash_const_iterator(it, self.debug_side_tables.end()) { Ptr::null() } else { it.second.get() }
    }

    #[inline]
    pub unsafe fn has_removed_breakpoints(
        removed: Ptr<vector<i32, allocator<i32>>>,
        remaining: Ptr<vector<i32, allocator<i32>>>,
    ) -> bool {
        // DCHECK(std::is_sorted(remaining.begin(), remaining.end()));
        for offset in rt::values(removed.begin().__i, removed.end().__i) {
            // Return true if we removed a breakpoint which is not part of remaining.
            if !binary_search(remaining.begin(), remaining.end(), offset.p()) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn remove_isolate(&self, isolate: Ptr<Isolate>) {
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let per_isolate_data_it = self.per_isolate_data.find_mut_3(isolate.p());
        if eq(per_isolate_data_it, self.per_isolate_data.end_mut()) {
            return;
        }
        rt::object!(
            removed_per_function =
                UnorderedMapI32VectorI32::construct_move(per_isolate_data_it.second.breakpoints_per_function.p())
        );
        self.per_isolate_data.erase(per_isolate_data_it);
        let begin = removed_per_function.begin_mut();
        let end = removed_per_function.end_mut();
        while !eq(begin, end) {
            {
                let entry = begin.deref();
                let func_index = entry.first;
                let removed = entry.second.p();
                rt::object!(vector<i32, allocator<i32>>, mut remaining = self.find_all_breakpoints(func_index));
                if Self::has_removed_breakpoints(removed, remaining.p()) {
                    self.recompile_liftoff_with_breakpoints(
                        func_index,
                        vector_of(remaining.p()).to_vector(),
                        Vector::new(),
                    );
                }
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(MutexGuard::new(self.debug_side_tables_mutex.p()));
            result = result.wrapping_add(content_size_map_2(self.debug_side_tables.p()));
            let begin = self.debug_side_tables.begin();
            let end = self.debug_side_tables.end();
            while !eq_hash_const_iterator(begin, end) {
                let parts = begin.deref();
                let table = parts.second.p();
                result = result.wrapping_add(table.estimate_current_memory_consumption());
                begin.inc();
            }
        }
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            result = result.wrapping_add(content_size(self.cached_debugging_code.p()));
            for code in rt::each(self.cached_debugging_code.begin().__i, self.cached_debugging_code.end().__i) {
                result = result.wrapping_add(
                    code.breakpoint_offsets
                        .size()
                        .wrapping_add(code.dead_breakpoints.size())
                        .wrapping_mul(size_of::<i32>()),
                );
            }
            result = result.wrapping_add(content_size_map_2(self.per_isolate_data.p()));
            let begin = self.per_isolate_data.begin();
            let end = self.per_isolate_data.end();
            while !eq_hash_const_iterator(begin, end) {
                let parts = begin.deref();
                let data = parts.second.p();
                // Inlined handling of {PerIsolateDebugData}.
                result = result.wrapping_add(content_size_map_2(data.breakpoints_per_function.p()));
                let begin_2 = data.breakpoints_per_function.begin();
                let end_2 = data.breakpoints_per_function.end();
                while !eq_hash_const_iterator(begin_2, end_2) {
                    let parts_2 = begin_2.deref();
                    let breakpoints = parts_2.second.p();
                    result = result.wrapping_add(content_size(breakpoints));
                    begin_2.inc();
                }
                begin.inc();
            }
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"DebugInfo: %zu\n".p(), rt::va!(result));
        }
        result
    }
}

impl FrameInspectionScope {
    #[inline]
    pub unsafe fn destroy(&self) { self.wasm_code_ref_scope.destroy(); }
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn get_debug_side_table(&self, code: Ptr<WasmCode>) -> Ptr<DebugSideTable> {
        rt::dcheck!(code.is_inspectable());
        {
            // Only hold the mutex temporarily. We can't hold it while generating the
            // debug side table, because compilation takes the {NativeModule} lock.
            let _guard = rt::scoped(MutexGuard::new(self.debug_side_tables_mutex.p()));
            let it = self.debug_side_tables.find_mut_2(code.p());
            if !eq(it, self.debug_side_tables.end_mut()) {
                return it.second.get();
            }
        }
        // Otherwise create the debug side table now.
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = generate_liftoff_debug_side_table(code));
        let ret_ = debug_side_table.get();
        // Check cache again, maybe another thread concurrently generated a debug
        // side table already.
        {
            let _guard = rt::scoped(MutexGuard::new(self.debug_side_tables_mutex.p()));
            let slot = self.debug_side_tables.index_copy_3(code.p());
            if !eq_unique_ptr(*slot, Ptr::null()) {
                return slot.get();
            }
            slot.assign_move::<(), (), ()>(debug_side_table.p());
        }
        // Print the code together with the debug table, if requested.
        code.maybe_print();
        ret_
    }

    /// Get the value of a local (including parameters) or stack value. Stack
    /// values follow the locals in the same index space.
    #[inline]
    pub unsafe fn get_value(
        &self,
        debug_side_table: Ptr<DebugSideTable>,
        debug_side_table_entry: Ptr<DebugSideTableEntry>,
        index: i32,
        stack_frame_base: usize,
        debug_break_fp: usize,
        isolate: Ptr<Isolate>,
    ) -> WasmValue {
        let value = debug_side_table.find_value(debug_side_table_entry, index);
        if value.is_constant() {
            match value.type_.kind() {
                ValueKind::I32 => {
                    rt::local!(v = WasmValue::construct_from_i32(value.i32_const));
                    return *v;
                }
                ValueKind::I64 => {
                    rt::local!(v = WasmValue::construct_from_isize(value.i32_const as isize));
                    return *v;
                }
                ValueKind::F32 => {
                    rt::local!(v = WasmValue::construct_from_float32(Float32::from_bits(value.i32_const as u32)));
                    return *v;
                }
                ValueKind::F64 => {
                    rt::local!(v = WasmValue::construct_from_float64(Float64::from_bits(value.i32_const as usize)));
                    return *v;
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if value.is_register() {
            rt::dcheck!(NULL_ADDRESS != debug_break_fp);
            let reg = LiftoffRegister::from_liftoff_code(*value.reg_code());
            let gp_addr = move |reg: Register| {
                debug_break_fp.wrapping_add(WasmDebugBreakFrameConstants::get_pushed_gp_register_offset(
                    reg.code() as i32
                ) as usize)
            };
            if reg.is_gp_pair() {
                rt::dcheck!(WASM_I64.eq(value.type_));
                let low_word = read_unaligned_value::<u32>(gp_addr(reg.low_gp()));
                let high_word = read_unaligned_value::<u32>(gp_addr(reg.high_gp()));
                rt::local!(v = WasmValue::construct_from_usize(((high_word as usize) << 32) | low_word as usize));
                return *v;
            }
            if reg.is_gp() {
                if WASM_I32.eq(value.type_) {
                    let addr: usize = gp_addr(reg.gp());
                    rt::local!(v = WasmValue::construct_from_u32(read_unaligned_value::<u32>(addr)));
                    return *v;
                } else if WASM_I64.eq(value.type_) {
                    rt::local!(v = WasmValue::construct_from_usize(read_unaligned_value::<usize>(gp_addr(reg.gp()))));
                    return *v;
                } else if value.type_.is_ref() {
                    let obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
                        TaggedObject::with_usize(read_unaligned_value::<usize>(gp_addr(reg.gp()))),
                        isolate,
                    );
                    // TODO(jkummerow): Consider changing {value->type} to be a
                    // CanonicalValueType.
                    rt::local!(v = WasmValue::construct_with_ref(obj, value.module.canonical_type(value.type_)));
                    return *v;
                } else {
                    unreachable!();
                }
            }
            rt::dcheck!(reg.is_fp() || reg.is_fp_pair());
            let code = reg.fp().code() as i32;
            let spilled_addr =
                debug_break_fp.wrapping_add(WasmDebugBreakFrameConstants::get_pushed_fp_register_offset(code) as usize);
            if WASM_F32.eq(value.type_) {
                rt::local!(v = WasmValue::construct_from_f32(read_unaligned_value::<f32>(spilled_addr)));
                return *v;
            } else if WASM_F64.eq(value.type_) {
                rt::local!(v = WasmValue::construct_from_f64(read_unaligned_value::<f64>(spilled_addr)));
                return *v;
            } else if WASM_S128.eq(value.type_) {
                rt::local!(
                    v = WasmValue::construct_from_simd128(Simd128::with_val_i8(read_unaligned_value_i8(spilled_addr)))
                );
                return *v;
            } else {
                // All other cases should have been handled above.
                unreachable!();
            }
        }
        // Otherwise load the value from the stack.
        let stack_address = stack_frame_base.wrapping_sub(*value.stack_offset() as usize);
        match value.type_.kind() {
            ValueKind::I32 => {
                rt::local!(v = WasmValue::construct_from_i32(read_unaligned_value::<i32>(stack_address)));
                *v
            }
            ValueKind::I64 => {
                rt::local!(v = WasmValue::construct_from_isize(read_unaligned_value::<isize>(stack_address)));
                *v
            }
            ValueKind::F32 => {
                rt::local!(v = WasmValue::construct_from_f32(read_unaligned_value::<f32>(stack_address)));
                *v
            }
            ValueKind::F64 => {
                rt::local!(v = WasmValue::construct_from_f64(read_unaligned_value::<f64>(stack_address)));
                *v
            }
            ValueKind::S128 => {
                rt::local!(
                    v = WasmValue::construct_from_simd128(Simd128::with_val_i8(read_unaligned_value_i8(stack_address)))
                );
                *v
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    TaggedObject::with_usize(read_unaligned_value::<usize>(stack_address)),
                    isolate,
                );
                rt::local!(v = WasmValue::construct_with_ref(obj, value.module.canonical_type(value.type_)));
                *v
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!()
            }
        }
    }

    /// After installing a Liftoff code object with a different set of breakpoints,
    /// update return addresses on the stack so that execution resumes in the new
    /// code. The frame layout itself should be independent of breakpoints.
    #[inline]
    pub unsafe fn update_return_addresses(
        &self,
        isolate: Ptr<Isolate>,
        new_code: Ptr<WasmCode>,
        stepping_frame: StackFrameId,
    ) {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !it.done() {
            'next: {
                let at_debug_break = it.frame().is_wasm_debug_break();
                let mut at_trap = false;
                if at_debug_break {
                    at_trap = it.frame().lookup_code().builtin_id() == builtin::WasmTrapHandlerThrowTrap;
                    it.advance();
                    check!(!it.done(), c"!it.done()");
                }
                if !it.frame().is_wasm() {
                    break 'next;
                }
                let frame = WasmFrame::cast(it.frame());
                if frame.native_module() != new_code.native_module() {
                    break 'next;
                }
                let code = frame.wasm_code();
                if !code.is_liftoff() || code.index() != new_code.index() {
                    break 'next;
                }
                if frame.id() == stepping_frame {
                    break 'next;
                }
                let return_location: ReturnLocation = if at_debug_break && !at_trap {
                    ReturnLocation::AfterBreakpoint
                } else {
                    ReturnLocation::AfterWasmCall
                };
                self.update_return_address(frame, new_code, return_location);
            }
            it.advance();
        }
    }

    #[inline]
    pub unsafe fn update_return_address(
        &self,
        frame: Ptr<WasmFrame>,
        new_code: Ptr<WasmCode>,
        return_location: ReturnLocation,
    ) {
        rt::dcheck!(new_code.is_liftoff());
        let summary: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            *t.as_wasm()
        };
        rt::dcheck!(summary.function_index() == new_code.index() as u32);
        rt::dcheck!(frame.native_module() == new_code.native_module());
        rt::dcheck!(frame.wasm_code().is_liftoff());
        // Only OSR-patch frames that are already running debugging code. The frame
        // layout of non-debugging Liftoff code is *not* identical to debugging
        // Liftoff code (debugging code spills register-held operand-stack slots in
        // OOL stubs and reserves a strictly larger frame), so resuming a
        // non-debugging frame in debugging code can write below SP and corrupt the
        // tagged-slot map.
        if matches!(frame.wasm_code().for_debugging(), ForDebugging::NotForDebugging) {
            return;
        }
        let new_pc = find_new_pc(frame, new_code, summary.code_offset(), return_location);
        *memory::<usize>(frame.fp().wrapping_sub(OSR_TARGET_OFFSET as usize)).m() = new_pc;
        // The frame position should still be the same after OSR.
        // DCHECK_EQ(old_position, FrameSummary::get_innermost(frame).as_wasm().SourcePosition());
    }

    #[inline]
    pub unsafe fn is_at_return(&self, frame: Ptr<WasmFrame>) -> bool {
        let summary: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            *t.as_wasm()
        };
        let position = summary.source_position();
        let native_module = frame.native_module();
        let opcode = *native_module.wire_bytes().index(position as usize);
        if opcode as i32 == EXPR_RETURN as i32 {
            return true;
        }
        // Another implicit return is at the last EXPR_END in the function body.
        let func_index = summary.function_index() as i32;
        let code = native_module.module().functions.index(func_index as usize).code;
        position as usize == code.end_offset().wrapping_sub(1) as usize
    }
}

impl PerIsolateDebugData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { breakpoints_per_function: UnorderedMapI32VectorI32::new(), stepping_frame: NO_ID }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.breakpoints_per_function.destroy(); }
}

impl DebugInfoImpl {
    /// Cache a fixed number of WasmCode objects that were generated for debugging.
    /// This is useful especially in stepping, because stepping code is cleared on
    /// every pause and re-installed on the next step.
    /// This is a LRU cache (most recently used entries first).
    pub const MAX_CACHED_DEBUGGING_CODE: usize = 3;
}

impl CachedDebuggingCode {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().func_index = other.func_index;
        self.breakpoint_offsets.construct(other.breakpoint_offsets.p());
        self.dead_breakpoints.construct(other.dead_breakpoints.p());
        self.m().code = other.code;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().func_index = other.func_index;
        self.breakpoint_offsets.assign(other.breakpoint_offsets.p());
        self.dead_breakpoints.assign(other.dead_breakpoints.p());
        self.m().code = other.code;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.dead_breakpoints.destroy();
        self.breakpoint_offsets.destroy();
    }
}

rt::forward!(PerIsolateDebugData as New: new() -> Self = Self::new);

impl DebugInfo {
    pub unsafe fn construct(&self, native_module: Ptr<NativeModule>) {
        self.m().impl_ = make_unique_debug_info_impl(native_module);
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    /// For the frame inspection methods below:
    /// {fp} is the frame pointer of the Liftoff frame, {debug_break_fp} that of
    /// the {WasmDebugBreak} frame (if any).
    pub unsafe fn get_num_locals(&self, pc: usize, isolate: Ptr<Isolate>) -> i32 {
        self.impl_.get_num_locals(pc, isolate)
    }

    pub unsafe fn get_local_value(
        &self,
        local: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: Ptr<Isolate>,
    ) -> WasmValue {
        self.impl_.get_local_value(local, pc, fp, debug_break_fp, isolate)
    }

    pub unsafe fn get_stack_depth(&self, pc: usize, isolate: Ptr<Isolate>) -> i32 {
        self.impl_.get_stack_depth(pc, isolate)
    }

    pub unsafe fn get_stack_value(
        &self,
        index: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: Ptr<Isolate>,
    ) -> WasmValue {
        self.impl_.get_stack_value(index, pc, fp, debug_break_fp, isolate)
    }

    pub unsafe fn get_function_at_address(&self, pc: usize, isolate: Ptr<Isolate>) -> Ptr<WasmFunction> {
        self.impl_.get_function_at_address(pc, isolate)
    }

    pub unsafe fn set_breakpoint(&self, func_index: i32, offset: i32, current_isolate: Ptr<Isolate>) {
        self.impl_.set_breakpoint(func_index, offset, current_isolate);
    }

    pub unsafe fn is_frame_blackboxed(&self, frame: Ptr<WasmFrame>) -> bool { self.impl_.is_frame_blackboxed(frame) }

    /// Returns true if we stay inside the passed frame (or a called frame) after
    /// the step. False if the frame will return after the step.
    pub unsafe fn prepare_step(&self, frame: Ptr<WasmFrame>) -> bool { self.impl_.prepare_step(frame) }

    pub unsafe fn prepare_step_out_to(&self, frame: Ptr<WasmFrame>) { self.impl_.prepare_step_out_to(frame); }

    pub unsafe fn clear_stepping(&self, isolate: Ptr<Isolate>) { self.impl_.clear_stepping_isolate(isolate); }

    /// Remove stepping code from a single frame; this is a performance
    /// optimization only, hitting debug breaks while not stepping and not at a set
    /// breakpoint would be unobservable otherwise.
    pub unsafe fn clear_stepping_wasm_frame(&self, frame: Ptr<WasmFrame>) { self.impl_.clear_stepping(frame); }

    pub unsafe fn is_stepping(&self, frame: Ptr<WasmFrame>) -> bool { self.impl_.is_stepping(frame) }

    pub unsafe fn remove_breakpoint(&self, func_index: i32, offset: i32, current_isolate: Ptr<Isolate>) {
        self.impl_.remove_breakpoint(func_index, offset, current_isolate);
    }

    pub unsafe fn remove_debug_side_tables(&self, code: Vector<Ptr<WasmCode>>) {
        self.impl_.remove_debug_side_tables(code);
    }

    /// Return the debug side table for the given code object, but only if it has
    /// already been created. This will never trigger generation of the table.
    pub unsafe fn get_debug_side_table_if_exists(&self, code: Ptr<WasmCode>) -> Ptr<DebugSideTable> {
        self.impl_.get_debug_side_table_if_exists(code)
    }

    pub unsafe fn remove_isolate(&self, isolate: Ptr<Isolate>) { self.impl_.remove_isolate(isolate); }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        self.impl_.estimate_current_memory_consumption()
    }
}

/// Return the next breakable position at or after {offset_in_func} in function
/// {func_index}, or 0 if there is none.
/// Note that 0 is never a breakable position in wasm, since the first byte
/// contains the locals count for the function.
pub unsafe fn find_next_breakable_position(
    native_module: Ptr<NativeModule>,
    func_index: i32,
    offset_in_func: i32,
) -> i32 {
    rt::object!(zone = Zone::construct(get_wasm_engine().allocator(), c"FindNextBreakablePosition".p()));
    let mut locals = BodyLocalDecls::new();
    let module_start = native_module.wire_bytes().begin();
    let func = native_module.module().functions.index(func_index as usize);
    rt::object!(
        iterator = BytecodeIterator::construct_with_decls(
            module_start.offset(func.code.offset() as isize),
            module_start.offset(func.code.end_offset() as isize),
            locals.p(),
            zone
        )
    );
    rt::dcheck!(0 < locals.encoded_size);
    if offset_in_func < 0 {
        return 0;
    }
    while iterator.has_next() {
        'next: {
            if iterator.pc_offset() < offset_in_func as u32 {
                break 'next;
            }
            if !WasmOpcodes::is_breakable(iterator.current()) {
                break 'next;
            }
            return iterator.pc_offset() as i32;
        }
        iterator.next();
    }
    0
}

pub unsafe fn set_break_on_entry_flag(script: Tagged<Script>, enabled: bool) {
    if script.break_on_entry() == enabled {
        return;
    }
    script.set_break_on_entry(enabled);
    // Update the "break_on_entry" flag on all live instances.
    let weak_instance_list = script.wasm_weak_instance_list();
    let isolate = Isolate::Current();
    let weak_instance_len = *Ptr::to(&mut weak_instance_list.length()).value_move();
    for i in 0..weak_instance_len {
        if weak_instance_list.get(i).is_cleared_weak() {
            continue;
        }
        let instance = cast::<WasmInstanceObject, HeapObject, _, Tagged<WasmInstanceObject>>(
            weak_instance_list.get(i).get_heap_object_weak(),
        );
        instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).set_break_on_entry(enabled as u8);
    }
}

impl WasmScript {
    pub unsafe fn set_break_point(
        script: DirectHandle<Script>,
        position: Ptr<i32>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if *position < 0 {
            return false;
        }
        // Find the function for this breakpoint.
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        let func_index = get_containing_wasm_function(module, *position as u32);
        if func_index < 0 {
            return false;
        }
        let func = module.functions.index(func_index as usize);
        let offset_in_func = (*position).wrapping_sub(func.code.offset() as i32);
        let breakable_offset = find_next_breakable_position(native_module.raw(), func_index, offset_in_func);
        if breakable_offset == 0 {
            return false;
        }
        *position.m() = (func.code.offset() as i32).wrapping_add(breakable_offset);
        Self::set_break_point_for_function(script, func_index, breakable_offset, break_point)
    }

    pub unsafe fn set_instrumentation_breakpoint(script: DirectHandle<Script>, break_point: DirectHandle<BreakPoint>) {
        // Special handling for on-entry breakpoints.
        Self::add_breakpoint_to_info(script, Self::ON_ENTRY_BREAKPOINT_POSITION, break_point);
        // Update the "break_on_entry" flag on all live instances.
        set_break_on_entry_flag(script.deref(), true);
    }

    pub unsafe fn set_break_point_on_first_breakable_for_function(
        script: DirectHandle<Script>,
        func_index: i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if func_index < 0 {
            return false;
        }
        let offset_in_func: i32 = 0;
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let breakable_offset = find_next_breakable_position(native_module.raw(), func_index, offset_in_func);
        if breakable_offset == 0 {
            return false;
        }
        Self::set_break_point_for_function(script, func_index, breakable_offset, break_point)
    }

    pub unsafe fn set_break_point_for_function(
        script: DirectHandle<Script>,
        func_index: i32,
        offset: i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        let isolate = Isolate::Current();
        rt::dcheck!(0 <= func_index);
        rt::dcheck!(0 != offset);
        // Find the function for this breakpoint.
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        let func = module.functions.index(func_index as usize);
        // Insert new break point into {wasm_breakpoint_infos} of the script.
        Self::add_breakpoint_to_info(script, (func.code.offset() as i32).wrapping_add(offset), break_point);
        native_module.arrow_mut().get_debug_info().set_breakpoint(func_index, offset, isolate);
        true
    }
}

pub unsafe fn get_breakpoint_pos(break_point_info_or_undef: TaggedObject) -> i32 {
    if is_undefined_object(break_point_info_or_undef) {
        return MAX_INT;
    }
    cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(break_point_info_or_undef).source_position()
}

pub unsafe fn find_breakpoint_info_insert_pos(breakpoint_infos: Tagged<FixedArray>, position: i32) -> i32 {
    // Find insert location via binary search, taking care of undefined values on
    // the right. {position} is either {ON_ENTRY_BREAKPOINT_POSITION} (which is -1),
    // or positive.
    rt::dcheck!(position == WasmScript::ON_ENTRY_BREAKPOINT_POSITION || position > 0);
    let mut left: i32 = 0; // inclusive
    let mut right = *Ptr::to(&mut breakpoint_infos.ulength()).value_move() as i32; // exclusive
    while right.wrapping_sub(left) > 1 {
        let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
        let mid_obj = breakpoint_infos.get(mid as u32);
        if get_breakpoint_pos(mid_obj) <= position {
            left = mid;
        } else {
            right = mid;
        }
    }
    let left_pos = get_breakpoint_pos(breakpoint_infos.get(left as u32));
    if left_pos < position { left.wrapping_add(1) } else { left }
}

pub unsafe fn has_breakpoint_at_position(script: Tagged<Script>, position: i32) -> bool {
    if !script.has_wasm_breakpoint_infos() {
        return false;
    }
    let breakpoint_infos = script.wasm_breakpoint_infos();
    let pos = find_breakpoint_info_insert_pos(breakpoint_infos, position);
    pos < *Ptr::to(&mut breakpoint_infos.ulength()).value_move() as i32
        && get_breakpoint_pos(breakpoint_infos.get(pos as u32)) == position
}

pub unsafe fn any_other_script_has_breakpoint_at_position(
    isolate: Ptr<Isolate>,
    script: Tagged<Script>,
    native_module: Ptr<NativeModule>,
    position: i32,
) -> bool {
    let wasm_scripts = isolate.debug().wasm_scripts_with_break_points();
    if wasm_scripts.is_null() {
        return false;
    }
    let wasm_scripts_len = *Ptr::to(&mut wasm_scripts.length()).value_move();
    for i in 0..wasm_scripts_len {
        let mut raw_script = TaggedHeapObject::new();
        if !wasm_scripts.get(i).get_heap_object_with_result_weak(raw_script.p()) {
            continue;
        }
        let other_script = cast::<Script, HeapObject, _, Tagged<Script>>(raw_script);
        if other_script.base.base.eq(script.base.base) {
            continue;
        }
        if (*Ptr::to(&mut rt::scoped(other_script.wasm_native_module()).0)).raw() != native_module {
            continue;
        }
        if has_breakpoint_at_position(other_script, position) {
            return true;
        }
    }
    false
}

impl WasmScript {
    pub unsafe fn clear_break_point(
        script: DirectHandle<Script>,
        position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if !script.has_wasm_breakpoint_infos() {
            return false;
        }
        let isolate = Isolate::Current();
        let breakpoint_infos = <DirectHandle<FixedArray>>::with_object(script.wasm_breakpoint_infos(), isolate);
        let int_pos = find_breakpoint_info_insert_pos(breakpoint_infos.deref(), position);
        rt::dcheck!(int_pos >= 0);
        let pos = int_pos as u32;
        let breakpoint_infos_len = *Ptr::to(&mut breakpoint_infos.ulength()).value_move();
        // Does a BreakPointInfo object already exist for this position?
        if pos == breakpoint_infos_len || get_breakpoint_pos(breakpoint_infos.get(pos)) != position {
            return false;
        }
        let info = <DirectHandle<BreakPointInfo>>::with_object(
            cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(breakpoint_infos.get(pos)),
            isolate,
        );
        BreakPointInfo::clear_break_point(isolate, info, break_point);
        // Check if there are no more breakpoints at this location.
        if info.get_break_point_count(isolate) == 0 {
            // Update array by moving breakpoints up one position.
            for i in pos..breakpoint_infos_len.wrapping_sub(1) {
                let entry = breakpoint_infos.get(i + 1);
                breakpoint_infos.set_value(i, entry, DEFAULT_MODE);
                if is_undefined_object(entry) {
                    break;
                }
            }
            // Make sure last array element is empty as a result.
            breakpoint_infos.set_value(
                breakpoint_infos_len.wrapping_sub(1),
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            if break_point.id() == Debug::INSTRUMENTATION_ID {
                // Special handling for instrumentation breakpoints.
                set_break_on_entry_flag(script.deref(), false);
            } else {
                rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
                if !any_other_script_has_breakpoint_at_position(isolate, script.deref(), native_module.raw(), position)
                {
                    // Remove the breakpoint from DebugInfo and recompile.
                    let module = native_module.arrow_mut().module();
                    let func_index = get_containing_wasm_function(module, position as u32);
                    native_module.arrow_mut().get_debug_info().remove_breakpoint(func_index, position, isolate);
                }
            }
        }
        true
    }

    pub unsafe fn clear_break_point_by_id(script: DirectHandle<Script>, breakpoint_id: i32) -> bool {
        if !script.has_wasm_breakpoint_infos() {
            return false;
        }
        let isolate = Isolate::Current();
        let breakpoint_infos = <DirectHandle<FixedArray>>::with_object(script.wasm_breakpoint_infos(), isolate);
        // If the array exists, it should not be empty.
        let breakpoint_infos_len = *Ptr::to(&mut breakpoint_infos.ulength()).value_move();
        rt::dcheck!(0 < breakpoint_infos_len);
        let mut i: u32 = 0;
        let e = breakpoint_infos_len;
        while i < e {
            'next: {
                let obj = DirectHandle::<Object, Handle<Object>>::with_object_object(breakpoint_infos.get(i), isolate);
                if is_undefined_object(obj.deref_object()) {
                    break 'next;
                }
                let breakpoint_info = cast::<BreakPointInfo, Object, _, DirectHandle<BreakPointInfo>>(obj);
                let mut breakpoint = <DirectHandle<BreakPoint>>::new();
                if BreakPointInfo::get_break_point_by_id(isolate, breakpoint_info, breakpoint_id)
                    .to_handle(breakpoint.p())
                {
                    // DCHECK(breakpoint->id() == breakpoint_id);
                    return Self::clear_break_point(script, breakpoint_info.source_position(), breakpoint);
                }
            }
            i += 1;
        }
        false
    }

    /// Remove all set breakpoints.
    pub unsafe fn clear_all_breakpoints(script: Tagged<Script>) {
        script.set_wasm_breakpoint_infos(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(Isolate::Current()).empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        set_break_on_entry_flag(script, false);
    }

    /// Helper functions that update the breakpoint info list.
    pub unsafe fn add_breakpoint_to_info(
        script: DirectHandle<Script>,
        position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) {
        let isolate = Isolate::Current();
        let breakpoint_infos: DirectHandle<FixedArray>;
        if script.has_wasm_breakpoint_infos() {
            breakpoint_infos =
                direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(script.wasm_breakpoint_infos(), isolate);
        } else {
            breakpoint_infos = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                4,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            script.set_wasm_breakpoint_infos(breakpoint_infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            isolate.debug().record_wasm_script_with_breakpoints(script);
        }
        let insert_pos = find_breakpoint_info_insert_pos(breakpoint_infos.deref(), position);
        let breakpoint_infos_len = *Ptr::to(&mut breakpoint_infos.ulength()).value_move();
        // If a BreakPointInfo object already exists for this position, add the new
        // breakpoint object and return.
        if insert_pos < breakpoint_infos_len as i32
            && get_breakpoint_pos(breakpoint_infos.get(insert_pos as u32)) == position
        {
            let old_info = <DirectHandle<BreakPointInfo>>::with_object(
                cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(breakpoint_infos.get(insert_pos as u32)),
                isolate,
            );
            BreakPointInfo::set_break_point(isolate, old_info, break_point);
            return;
        }
        // Enlarge break positions array if necessary.
        let need_realloc = !is_undefined_object(breakpoint_infos.get(breakpoint_infos_len.wrapping_sub(1)));
        let mut new_breakpoint_infos = breakpoint_infos;
        if need_realloc {
            new_breakpoint_infos = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                2u32.wrapping_mul(breakpoint_infos_len),
                AllocationType::Old,
                AllocationHint::new(),
            ));
            script.set_wasm_breakpoint_infos(new_breakpoint_infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            // Copy over the entries [0, insert_pos).
            for i in 0..insert_pos {
                new_breakpoint_infos.set_value(i as u32, breakpoint_infos.get(i as u32), DEFAULT_MODE);
            }
        }
        // Move elements [insert_pos, ...] up by one.
        let mut i = (breakpoint_infos_len as i32).wrapping_sub(1);
        while i >= insert_pos {
            'next: {
                let entry = breakpoint_infos.get(i as u32);
                if is_undefined_object(entry) {
                    break 'next;
                }
                new_breakpoint_infos.set_value(i.wrapping_add(1) as u32, entry, DEFAULT_MODE);
            }
            i = i.wrapping_sub(1);
        }
        // Generate new BreakpointInfo.
        let breakpoint_info = isolate.factory().new_break_point_info(position);
        BreakPointInfo::set_break_point(isolate, breakpoint_info, break_point);
        // Now insert new position at insert_pos.
        new_breakpoint_infos.set_value(
            insert_pos as u32,
            TaggedObject::from_tagged_impl(breakpoint_info.deref().base.base),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn get_possible_breakpoints(
        native_module: Ptr<NativeModule>,
        start: Ptr<Location>,
        end: Ptr<Location>,
        locations: Ptr<vector<BreakLocation, allocator<BreakLocation>>>,
    ) -> bool {
        let module = native_module.module();
        let functions = module.functions.p();
        if start.get_line_number() != 0
            || start.get_column_number() < 0
            || (!end.is_empty()
                && (end.get_line_number() != 0
                    || end.get_column_number() < 0
                    || end.get_column_number() < start.get_column_number()))
        {
            return false;
        }
        // start_func_index, start_offset and end_func_index is inclusive.
        // end_offset is exclusive.
        // start_offset and end_offset are module-relative byte offsets.
        // We set strict to false because offsets may be between functions.
        let start_func_index = get_nearest_wasm_function(module, start.get_column_number() as u32);
        if start_func_index < 0 {
            return false;
        }
        let start_offset = start.get_column_number() as u32;
        let end_func_index: i32;
        let end_offset: u32;
        if end.is_empty() {
            // Default: everything till the end of the Script.
            end_func_index = functions.size().wrapping_sub(1) as i32;
            end_offset = functions.index(end_func_index as usize).code.end_offset();
        } else {
            // If end is specified: Use it and check for valid input.
            end_offset = end.get_column_number() as u32;
            end_func_index = get_nearest_wasm_function(module, end_offset);
            rt::dcheck!(end_func_index >= start_func_index);
        }
        if start_func_index == end_func_index
            && start_offset > functions.index(end_func_index as usize).code.end_offset()
        {
            return false;
        }
        rt::object!(zone = Zone::construct(get_wasm_engine().allocator(), c"GetPossibleBreakpoints".p()));
        let module_start = native_module.wire_bytes().begin();
        let mut func_idx = start_func_index;
        while func_idx <= end_func_index {
            'next: {
                let func = functions.index(func_idx as usize);
                if func.code.length() == 0 {
                    break 'next;
                }
                let mut locals = BodyLocalDecls::new();
                rt::object!(
                    iterator = BytecodeIterator::construct_with_decls(
                        module_start.offset(func.code.offset() as isize),
                        module_start.offset(func.code.end_offset() as isize),
                        locals.p(),
                        zone
                    )
                );
                rt::dcheck!(0 < locals.encoded_size);
                'outer: while iterator.has_next() {
                    'next2: {
                        let total_offset = func.code.offset().wrapping_add(iterator.pc_offset());
                        if total_offset >= end_offset {
                            rt::dcheck!(end_func_index == func_idx);
                            break 'outer;
                        }
                        if total_offset < start_offset {
                            break 'next2;
                        }
                        if !WasmOpcodes::is_breakable(iterator.current()) {
                            break 'next2;
                        }
                        locations.emplace_back_with_3_args_2::<i32, Ptr<u32>, BreakLocationType, _, _, _>(
                            0,
                            total_offset,
                            BreakLocationType::CommonBreakLocation,
                        );
                    }
                    iterator.next();
                }
            }
            func_idx = func_idx.wrapping_add(1);
        }
        true
    }
}

pub unsafe fn check_break_point(
    isolate: Ptr<Isolate>,
    break_point: DirectHandle<BreakPoint>,
    frame_id: StackFrameId,
) -> bool {
    // The condition of another break point at the same position might have
    // disabled the debugger (e.g. an embedder that dispatches `debugger.disable`
    // synchronously from within the condition). Don't evaluate any further
    // conditions in that case, debug-evaluate requires an active debugger.
    if !isolate.debug().is_active() {
        return false;
    }
    if break_point.condition().length() == 0 {
        return true;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let condition = <DirectHandle<String>>::with_object(break_point.condition(), isolate);
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    // The Wasm engine doesn't perform any sort of inlining.
    let inlined_jsframe_index: i32 = 0;
    let throw_on_side_effect = false;
    if !DebugEvaluate::local(isolate, frame_id, inlined_jsframe_index, condition, throw_on_side_effect, 0)
        .to_handle_direct_handle_ptr(result.p())
    {
        isolate.clear_exception();
        return false;
    }
    Object::boolean_value(result.deref_object(), isolate)
}

impl WasmScript {
    /// Return an empty handle if no breakpoint is hit at that location, or a
    /// FixedArray with all hit breakpoint objects.
    pub unsafe fn check_break_points(
        isolate: Ptr<Isolate>,
        script: DirectHandle<Script>,
        position: i32,
        frame_id: StackFrameId,
    ) -> MaybeDirectHandle<FixedArray> {
        if !script.has_wasm_breakpoint_infos() {
            return MaybeDirectHandle::new();
        }
        let breakpoint_infos = <DirectHandle<FixedArray>>::with_object(script.wasm_breakpoint_infos(), isolate);
        let insert_pos = find_breakpoint_info_insert_pos(breakpoint_infos.deref(), position);
        if insert_pos >= *Ptr::to(&mut breakpoint_infos.ulength()).value_move() as i32 {
            return MaybeDirectHandle::new();
        }
        let maybe_breakpoint_info = DirectHandle::<Object, Handle<Object>>::with_object_object(
            breakpoint_infos.get(insert_pos as u32),
            isolate,
        );
        if is_undefined_object(maybe_breakpoint_info.deref_object()) {
            return MaybeDirectHandle::new();
        }
        let breakpoint_info = cast::<BreakPointInfo, Object, _, DirectHandle<BreakPointInfo>>(maybe_breakpoint_info);
        if breakpoint_info.source_position() != position {
            return MaybeDirectHandle::new();
        }
        let break_points = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(breakpoint_info.break_points().base.base),
            isolate,
        );
        if !is_fixed_array(break_points.deref_object()) {
            if !check_break_point(isolate, cast::<BreakPoint, Object, _, _>(break_points), frame_id) {
                // A breakpoint that doesn't break mutes traps. (Rule enables the
                // "Never Pause Here" feature.)
                isolate.debug().set_muted_wasm_location(script, position);
                return MaybeDirectHandle::new();
            }
            // If breakpoint does fire, clear any prior muting behavior.
            isolate.debug().clear_muted_location();
            let break_points_hit = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            break_points_hit.set_value(0, break_points.deref_object(), DEFAULT_MODE);
            return MaybeDirectHandle::from_direct_handle(break_points_hit);
        }
        let array = cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(break_points);
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        let break_points_hit = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            array_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut break_points_hit_count: u32 = 0;
        for i in 0..array_len {
            let break_point = <DirectHandle<BreakPoint>>::with_object(
                cast::<BreakPoint, Object, _, Tagged<BreakPoint>>(array.get(i)),
                isolate,
            );
            if check_break_point(isolate, break_point, frame_id) {
                break_points_hit.set_value(
                    break_points_hit_count,
                    TaggedObject::from_tagged_impl(break_point.deref().base.base),
                    DEFAULT_MODE,
                );
                break_points_hit_count = break_points_hit_count.wrapping_add(1);
            }
        }
        if break_points_hit_count == 0 {
            return MaybeDirectHandle::new();
        }
        break_points_hit.right_trim(isolate, break_points_hit_count);
        MaybeDirectHandle::from_direct_handle(break_points_hit)
    }
}
