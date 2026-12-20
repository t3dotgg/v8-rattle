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
use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::lib::algorithm::{
    EqDebugSideTableEntry, binary_search, lower_bound, lower_bound_with_comp, sort_wrap_iter, unique,
};
use crate::lib::functional::{HashPtr, hash};
use crate::lib::hash_table::{HashNodePerIsolateDebugData, __hash_const_iterator, __hash_iterator, __hash_node};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{ConstructCopy, allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetI32Allocator;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapDebugSideTable, UnorderedMapI32VectorI32, UnorderedMapPerIsolateDebugData, __hash_map_const_iterator,
    __hash_map_iterator, eq, eq_hash_const_iterator,
};
use crate::lib::utility::{PairI32ConstI32Vector, PairWasmCodeConst};
use crate::lib::vector::vector;
use crate::opaque::{HashValueTypeDebugSideTable, HashValueTypeI32VectorI32};
use crate::src::base::logging::{check, check_lt_3, fatal, unreachable};
use crate::src::base::memory::{memory, read_unaligned_value, read_unaligned_value_i8};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::unique_array::{UniqueArray, eq_span, unique_copy_of};
use crate::src::base::vector::{ConstVector, Vector, array_vector_const, vector_of, vector_of_with_size};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{AllocationHint, AllocationType, MAX_INT, NO_ID, StackFrameId};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::algorithm::{iter_swap_cached_debugging_code, lower_bound_entry_value};
use crate::src::copies::lib::memory::make_unique_debug_info_impl;
use crate::src::debug::debug::{Debug, StepAction};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType, Location};
use crate::src::execution::frames::{
    CommonFrame, FrameSummary, StackFrame, StackFrameIterator, StackFrameIteratorBase, WasmFrame, WasmFrameSummary,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::x64::frame_constants_x64::WasmDebugBreakFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::{BreakPoint, BreakPointInfo};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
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
use crate::src::utils::utils::print_f;
use crate::src::wasm::baseline::liftoff_bailout_reasons::liftoff_bailout_reason_to_string;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation, generate_liftoff_debug_side_table,
};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder::{BodyLocalDecls, BytecodeIterator, FunctionBody};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::std_object_sizes::{content_size, content_size_map_2};
use crate::src::wasm::value_type::{ValueKind, ValueType, ValueTypeBase, WASM_F32, WASM_F64, WASM_I32, WASM_I64, WASM_S128};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::OSR_TARGET_OFFSET;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_code_manager, get_wasm_engine};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule, get_containing_wasm_function, get_nearest_wasm_function};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmScript, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{EXPR_RETURN, WasmOpcodes};
use crate::src::wasm::wasm_subtyping::equivalent_types_with_module2;
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::iterator::{iterator_range, make_iterator_range};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::vector_of_2;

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
    pub unsafe fn destroy(this: *mut Self) {
        vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::destroy_2(&raw mut (*this).entries);
    }
}

rt::forward!(DebugSideTable as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub module: *const WasmModule,
    pub storage: EntryStorage,
    /// if kind == kConstant
    pub i32_const: i32,
}

impl EntryValue {
    /// if kind == Register
    #[inline(always)]
    pub unsafe fn reg_code(&self) -> *mut i32 { &raw const self.i32_const as *mut i32 }

    /// if kind == kStack
    #[inline(always)]
    pub unsafe fn stack_offset(&self) -> *mut i32 { &raw const self.i32_const as *mut i32 }
}

impl EntryValue {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).index != (*other).index {
            return false;
        }
        if !equivalent_types_with_module2((*this).type_, (*other).type_, (*this).module, (*other).module) {
            return false;
        }
        if (*this).storage != (*other).storage {
            return false;
        }
        match (*this).storage {
            EntryStorage::Constant => (*this).i32_const == (*other).i32_const,
            EntryStorage::Register => *(*this).reg_code() == *(*other).reg_code(),
            EntryStorage::Stack => *(*this).stack_offset() == *(*other).stack_offset(),
        }
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { matches!((*this).storage, EntryStorage::Constant) }

    #[inline]
    pub unsafe fn is_register(this: *const Self) -> bool { matches!((*this).storage, EntryStorage::Register) }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            index: 0,
            type_: ValueType::new(),
            module: std::ptr::null::<WasmModule>(),
            storage: EntryStorage::Constant,
            i32_const: 0,
        }
    }
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn with_stack_height(
        pc_offset: i32,
        stack_height: i32,
        changed_values: *mut vector<EntryValue, allocator<EntryValue>>,
    ) -> Self {
        Self {
            pc_offset,
            stack_height,
            changed_values: vector::<EntryValue, allocator<EntryValue>>::new_move(changed_values),
        }
    }

    /// Constructor for map lookups (only initializes the {pc_offset}).
    #[inline]
    pub unsafe fn new(pc_offset: i32) -> Self {
        Self { pc_offset, stack_height: 0, changed_values: vector::<EntryValue, allocator<EntryValue>>::new() }
    }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { (*this).pc_offset }

    /// Stack height, including locals.
    #[inline]
    pub unsafe fn stack_height(this: *const Self) -> i32 { (*this).stack_height }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn changed_values(this: *const Self) -> ConstVector<EntryValue> {
        vector_of_2::<
            *const vector<EntryValue, allocator<EntryValue>>,
            ConstVector<EntryValue>,
            *const EntryValue,
            vector<EntryValue, allocator<EntryValue>>,
        >(&raw const (*this).changed_values)
    }

    #[inline]
    pub unsafe fn find_changed_value(this: *const Self, stack_index: i32) -> *const EntryValue {
        let it = lower_bound_entry_value(
            vector::<EntryValue, allocator<EntryValue>>::begin(&raw const (*this).changed_values),
            vector::<EntryValue, allocator<EntryValue>>::end(&raw const (*this).changed_values),
            &raw const stack_index,
            |changed_value: *const EntryValue, stack_index: i32| (*changed_value).index < stack_index,
        );
        if !eq_wrap_iter_wrap_iter::<EntryValue>(
            it,
            vector::<EntryValue, allocator<EntryValue>>::end(&raw const (*this).changed_values),
        ) && (*it.arrow()).index == stack_index
        {
            it.deref()
        } else {
            std::ptr::null::<EntryValue>()
        }
    }
}

impl rt::Destroy for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTableEntry) { DebugSideTableEntry::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPositionLess {
    pub _empty: u8,
}

impl EntryPositionLess {
    #[inline]
    pub unsafe fn call(self, a: *const DebugSideTableEntry, b: *const DebugSideTableEntry) -> bool {
        DebugSideTableEntry::pc_offset(a) < DebugSideTableEntry::pc_offset(b)
    }
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            pc_offset: (*other).pc_offset,
            stack_height: (*other).stack_height,
            changed_values: vector::<EntryValue, allocator<EntryValue>>::new_move(&raw mut (*other).changed_values),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<EntryValue, allocator<EntryValue>>::destroy(&raw mut (*this).changed_values);
    }
}

impl DebugSideTable {
    #[inline]
    pub unsafe fn new(
        num_locals: i32,
        entries: *mut vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
    ) -> Self {
        Self { num_locals, entries: vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::new_move(entries) }
    }

    #[inline]
    pub unsafe fn get_entry(this: *const Self, pc_offset: i32) -> *const DebugSideTableEntry {
        let it = lower_bound_with_comp::<__wrap_iter<*const DebugSideTableEntry>, DebugSideTableEntry, EntryPositionLess>(
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::begin(&raw const (*this).entries),
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::end(&raw const (*this).entries),
            &rt::scoped(DebugSideTableEntry::new(pc_offset)).0,
            EntryPositionLess { _empty: 0 },
        );
        if eq_wrap_iter_wrap_iter::<DebugSideTableEntry>(
            it,
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::end(&raw const (*this).entries),
        ) || DebugSideTableEntry::pc_offset(it.arrow()) != pc_offset
        {
            return std::ptr::null::<DebugSideTableEntry>();
        }
        it.deref()
    }

    #[inline]
    pub unsafe fn find_value(
        this: *const Self,
        mut entry: *const DebugSideTableEntry,
        stack_index: i32,
    ) -> *const EntryValue {
        loop {
            let value = DebugSideTableEntry::find_changed_value(entry, stack_index);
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
    pub unsafe fn entries(this: *const Self) -> iterator_range<__wrap_iter<*const DebugSideTableEntry>> {
        make_iterator_range::<__wrap_iter<*const DebugSideTableEntry>>(
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::begin(&raw const (*this).entries),
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::end(&raw const (*this).entries),
        )
    }

    #[inline]
    pub unsafe fn num_locals(this: *const Self) -> i32 { (*this).num_locals }
}

rt::forward!(DebugSideTableEntry as NewWithZone<*mut DebugSideTableEntry, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(DebugSideTableEntry as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(EntryValue as New: new() -> Self = Self::new);
rt::forward!(EntryValue as EqDebugSideTableEntry: eq(this: *const Self, other: *const Self) -> bool = Self::eq);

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
    frame: *mut WasmFrame,
    wasm_code: *mut WasmCode,
    byte_offset: i32,
    return_location: ReturnLocation,
) -> usize {
    let new_pos_table = WasmCode::source_positions(wasm_code);
    // Find the size of the call instruction by computing the distance from the
    // source position entry to the return address.
    let old_code = WasmFrame::wasm_code(frame);
    let pc_offset =
        StackFrame::pc(frame as *const StackFrame).wrapping_sub(WasmCode::instruction_start(old_code)) as i32;
    let old_pos_table = WasmCode::source_positions(old_code);
    let mut call_offset: i32 = -1;
    rt::local!(
        old_it = SourcePositionTableIterator::construct_with_bytes(
            old_pos_table,
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry
        )
    );
    while !SourcePositionTableIterator::done(old_it) && SourcePositionTableIterator::code_offset(old_it) < pc_offset {
        call_offset = SourcePositionTableIterator::code_offset(old_it);
        SourcePositionTableIterator::advance(old_it);
    }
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
            check!(!SourcePositionTableIterator::done(it), c"!it.done()");
            if SourcePositionTableIterator::source_position(it).script_offset() == byte_offset {
                break;
            }
            SourcePositionTableIterator::advance(it);
        }
        while !SourcePositionTableIterator::is_statement(it) {
            SourcePositionTableIterator::advance(it);
            check!(!SourcePositionTableIterator::done(it), c"!it.done()");
        }
        return WasmCode::instruction_start(wasm_code)
            .wrapping_add(SourcePositionTableIterator::code_offset(it) as usize)
            .wrapping_add(call_instruction_size as usize);
    }
    // If {return_location == AfterWasmCall}, the frame is waiting for a call or
    // trap to return. Multiple calls or Out-Of-Line (OOL) traps can be emitted
    // for the same bytecode offset. Because the only source position difference
    // between {old_code} and {new_code} is whether a breakpoint is emitted at the
    // start of each instruction (before any calls or OOL traps for that
    // instruction), the number of matching entries *after* {call_offset} is
    // identical in both tables.
    let mut remaining_matches: usize = 0;
    while !SourcePositionTableIterator::done(old_it) {
        if SourcePositionTableIterator::source_position(old_it).script_offset() == byte_offset {
            remaining_matches = remaining_matches.wrapping_add(1);
        }
        SourcePositionTableIterator::advance(old_it);
    }
    rt::object!(SmallVector<i32, 4>, matching_offsets = <SmallVector<i32, 4>>::construct::<{ INLINE_SIZE_4 }>());
    {
        rt::local!(
            it = SourcePositionTableIterator::construct_with_bytes(
                new_pos_table,
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        while !SourcePositionTableIterator::done(it) {
            if SourcePositionTableIterator::source_position(it).script_offset() == byte_offset {
                <SmallVector<i32, 4>>::push_back(matching_offsets, SourcePositionTableIterator::code_offset(it));
            }
            SourcePositionTableIterator::advance(it);
        }
    }
    check_lt_3!(
        remaining_matches,
        <SmallVector<i32, 4>>::size(matching_offsets),
        c"remaining_matches < matching_offsets.size()"
    );
    let code_offset = *<SmallVector<i32, 4>>::index_mut(
        matching_offsets,
        <SmallVector<i32, 4>>::size(matching_offsets).wrapping_sub(1).wrapping_sub(remaining_matches),
    );
    WasmCode::instruction_start(wasm_code)
        .wrapping_add(code_offset as usize)
        .wrapping_add(call_instruction_size as usize)
}

impl DebugSideTable {
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(
            ostream::shl_usize(
                print_str(
                    ostream::shl_i32(print_str(os, c"Debug side table (".as_ptr()), (*this).num_locals),
                    c" locals, ".as_ptr(),
                ),
                vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::size(&raw const (*this).entries),
            ),
            c" entries):\n".as_ptr(),
        );
        for entry in rt::each(
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::begin(&raw const (*this).entries).__i,
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::end(&raw const (*this).entries).__i,
        ) {
            DebugSideTableEntry::print(entry, os);
        }
        print_str(os, c"\n".as_ptr());
    }
}

impl DebugSideTableEntry {
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(
            ostream::shl_i32(
                print_str(
                    ostream::shl_2(
                        ostream::shl_i32(ostream::shl_2(print___iom_t6(os, setw(6)), Some(hex)), (*this).pc_offset),
                        Some(dec),
                    ),
                    c" stack height ".as_ptr(),
                ),
                (*this).stack_height,
            ),
            c" [".as_ptr(),
        );
        for value in rt::each(
            vector::<EntryValue, allocator<EntryValue>>::begin(&raw const (*this).changed_values).__i,
            vector::<EntryValue, allocator<EntryValue>>::end(&raw const (*this).changed_values).__i,
        ) {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(os, c" ".as_ptr()), {
                        ValueTypeBase::name(t.p(), &raw const (*value).type_.base);
                        t.live()
                    }),
                    c":".as_ptr(),
                );
            }
            match (*value).storage {
                EntryStorage::Constant => {
                    ostream::shl_i32(print_str(os, c"const#".as_ptr()), (*value).i32_const);
                }
                EntryStorage::Register => {
                    ostream::shl_i32(print_str(os, c"reg#".as_ptr()), *(*value).reg_code());
                }
                EntryStorage::Stack => {
                    ostream::shl_i32(print_str(os, c"stack#".as_ptr()), *(*value).stack_offset());
                }
            }
        }
        print_str(os, c" ]\n".as_ptr());
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        content_size::<EntryValue>(&raw const (*this).changed_values)
    }
}

impl DebugSideTable {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize =
            size_of::<Self>().wrapping_add(content_size::<DebugSideTableEntry>(&raw const (*this).entries));
        for entry in rt::each(
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::begin(&raw const (*this).entries).__i,
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::end(&raw const (*this).entries).__i,
        ) {
            result = result.wrapping_add(DebugSideTableEntry::estimate_current_memory_consumption(entry));
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoImpl {
    pub native_module: *mut NativeModule,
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
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapPerIsolateDebugData::destroy_2(&raw mut (*this).per_isolate_data);
        vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::destroy_2(
            &raw mut (*this).cached_debugging_code,
        );
        Mutex::destroy(&raw mut (*this).mutex);
        UnorderedMapDebugSideTable::destroy_4(&raw mut (*this).debug_side_tables);
        Mutex::destroy(&raw mut (*this).debug_side_tables_mutex);
    }
}

rt::forward!(DebugInfoImpl as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameInspectionScope {
    pub wasm_code_ref_scope: WasmCodeRefScope,
    pub code: *mut WasmCode,
    pub pc_offset: i32,
    pub debug_side_table: *const DebugSideTable,
    pub debug_side_table_entry: *const DebugSideTableEntry,
}

impl FrameInspectionScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, debug_info: *mut DebugInfoImpl, pc: usize, isolate: *mut Isolate) {
        WasmCodeRefScope::construct(&raw mut (*this).wasm_code_ref_scope);
        (*this).code = WasmCodeManager::lookup_code_isolate(get_wasm_code_manager(), isolate, pc);
        (*this).pc_offset = pc.wrapping_sub(WasmCode::instruction_start((*this).code)) as i32;
        (*this).debug_side_table = if WasmCode::is_inspectable((*this).code) {
            DebugInfoImpl::get_debug_side_table(debug_info, (*this).code)
        } else {
            std::ptr::null::<DebugSideTable>()
        };
        (*this).debug_side_table_entry = if !(*this).debug_side_table.is_null() {
            DebugSideTable::get_entry((*this).debug_side_table, (*this).pc_offset)
        } else {
            std::ptr::null::<DebugSideTableEntry>()
        };
    }

    #[inline]
    pub unsafe fn is_inspectable(this: *const Self) -> bool { !(*this).debug_side_table_entry.is_null() }
}

impl rt::Destroy for FrameInspectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameInspectionScope) { FrameInspectionScope::destroy(this) }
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
    pub breakpoint_offsets: UniqueArray<i32, *const i32>,
    pub dead_breakpoints: UniqueArray<i32, *const i32>,
    pub code: *mut WasmCode,
}

impl rt::Destroy for CachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut CachedDebuggingCode) { CachedDebuggingCode::destroy(this) }
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, native_module: *mut NativeModule) {
        (*this).native_module = native_module;
        Mutex::construct(&raw mut (*this).debug_side_tables_mutex);
        (*this).debug_side_tables = UnorderedMapDebugSideTable::new();
        Mutex::construct(&raw mut (*this).mutex);
        (*this).cached_debugging_code = vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::new();
        (*this).per_isolate_data = UnorderedMapPerIsolateDebugData::new();
    }

    #[inline]
    pub unsafe fn get_num_locals(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        rt::object!(scope = FrameInspectionScope::construct(this, pc, isolate));
        if !FrameInspectionScope::is_inspectable(scope) {
            return 0;
        }
        DebugSideTable::num_locals((*scope).debug_side_table)
    }

    #[inline]
    pub unsafe fn get_local_value(
        this: *mut Self,
        local: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        rt::object!(scope = FrameInspectionScope::construct(this, pc, isolate));
        Self::get_value(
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
    pub unsafe fn get_stack_depth(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        rt::object!(scope = FrameInspectionScope::construct(this, pc, isolate));
        if !FrameInspectionScope::is_inspectable(scope) {
            return 0;
        }
        let num_locals = DebugSideTable::num_locals((*scope).debug_side_table);
        let stack_height = DebugSideTableEntry::stack_height((*scope).debug_side_table_entry);
        stack_height.wrapping_sub(num_locals)
    }

    #[inline]
    pub unsafe fn get_stack_value(
        this: *mut Self,
        index: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        rt::object!(scope = FrameInspectionScope::construct(this, pc, isolate));
        let num_locals = DebugSideTable::num_locals((*scope).debug_side_table);
        let value_count = DebugSideTableEntry::stack_height((*scope).debug_side_table_entry);
        if num_locals.wrapping_add(index) >= value_count {
            return WasmValue::new();
        }
        Self::get_value(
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
    pub unsafe fn get_function_at_address(this: *mut Self, pc: usize, isolate: *mut Isolate) -> *const WasmFunction {
        rt::object!(scope = FrameInspectionScope::construct(this, pc, isolate));
        let module = NativeModule::module((*this).native_module);
        vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*module).functions,
            WasmCode::index((*scope).code) as usize,
        )
    }

    /// If the frame position is not in the list of breakpoints, return that
    /// position. Return 0 otherwise.
    /// This is used to generate a "dead breakpoint" in Liftoff, which is necessary
    /// for OSR to find the correct return address.
    #[inline]
    pub unsafe fn dead_breakpoint(this: *mut Self, frame: *mut WasmFrame, breakpoints: ConstVector<i32>) -> i32 {
        let summary: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            *FrameSummary::as_wasm(t.live())
        };
        let func_index = WasmFrameSummary::function_index(&raw const summary) as i32;
        let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*NativeModule::module((*this).native_module)).functions,
            func_index as usize,
        );
        let offset =
            WasmFrameSummary::source_position(&raw const summary).wrapping_sub((*function).code.offset() as i32);
        if binary_search::<*const i32, i32>(breakpoints.begin(), breakpoints.end(), &raw const offset) {
            return 0;
        }
        offset
    }

    /// Find the dead breakpoints (see above) for all Wasm frames of the given
    /// function that are currently paused at a breakpoint.
    #[inline]
    pub unsafe fn dead_breakpoints(
        ret: *mut vector<i32, allocator<i32>>,
        this: *mut Self,
        func_index: i32,
        breakpoints: ConstVector<i32>,
        isolate: *mut Isolate,
    ) {
        let isolate_it =
            UnorderedMapPerIsolateDebugData::find_mut_ptr(&raw mut (*this).per_isolate_data, &raw const isolate);
        let stepping_frame: StackFrameId = if eq::<*mut Isolate, PerIsolateDebugData>(
            isolate_it,
            UnorderedMapPerIsolateDebugData::end_mut(&raw mut (*this).per_isolate_data),
        ) {
            NO_ID
        } else {
            (*isolate_it.arrow()).second.stepping_frame
        };
        *ret = vector::<i32, allocator<i32>>::new();
        let _dead_breakpoints = rt::guard(ret);
        {
            rt::local!(it = StackFrameIterator::construct(isolate));
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                'next: {
                    if !StackFrame::is_wasm_debug_break(StackFrameIterator::frame(it)) {
                        break 'next;
                    }
                    let at_trap = Code::builtin_id(StackFrame::lookup_code(StackFrameIterator::frame(it)).arrow())
                        == builtin::WasmTrapHandlerThrowTrap;
                    StackFrameIterator::advance(it);
                    check!(!StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"!it.done()");
                    // Frames paused at a trap (rather than a breakpoint) are patched using
                    // AfterWasmCall and do not need a dead breakpoint; skip the underlying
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
                    if WasmFrame::native_module(wasm_frame) != (*this).native_module {
                        break 'next;
                    }
                    let code = WasmFrame::wasm_code(wasm_frame);
                    if !WasmCode::is_liftoff(code)
                        || WasmCode::index(code) != func_index
                        || matches!(WasmCode::for_debugging(code), ForDebugging::NotForDebugging)
                    {
                        break 'next;
                    }
                    let offset = Self::dead_breakpoint(this, wasm_frame, breakpoints);
                    if offset != 0 {
                        vector::<i32, allocator<i32>>::push_back_copy(ret, offset);
                    }
                }
                StackFrameIterator::advance(it);
            }
        }
        sort_wrap_iter::<i32>(
            vector::<i32, allocator<i32>>::begin_mut(ret),
            vector::<i32, allocator<i32>>::end_mut(ret),
        );
        vector::<i32, allocator<i32>>::erase_wrap_iter(
            ret,
            __wrap_iter::<*const i32>::from_ptr(unique::<__wrap_iter<*mut i32>>(
                vector::<i32, allocator<i32>>::begin_mut(ret),
                vector::<i32, allocator<i32>>::end_mut(ret),
            )),
            __wrap_iter::<*const i32>::from_ptr(vector::<i32, allocator<i32>>::end_mut(ret)),
        );
        core::mem::forget(_dead_breakpoints);
    }

    #[inline]
    pub unsafe fn recompile_liftoff_with_breakpoints(
        this: *mut Self,
        func_index: i32,
        offsets: ConstVector<i32>,
        dead_breakpoints: ConstVector<i32>,
    ) -> *mut WasmCode {
        let for_debugging: ForDebugging = if offsets.size() == 1 && *offsets.index(0) == 0 {
            ForDebugging::ForStepping
        } else {
            ForDebugging::WithBreakpoints
        };
        // Check the cache first.
        let begin = vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::begin_mut(
            &raw mut (*this).cached_debugging_code,
        );
        let mut it = begin;
        let end = vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::end_mut(
            &raw mut (*this).cached_debugging_code,
        );
        while !eq_wrap_iter::<CachedDebuggingCode>(it, end) {
            if (*it.arrow()).func_index == func_index
                && eq_span::<i32, *const i32>(
                    &raw const (*it.arrow()).breakpoint_offsets,
                    span::<i32, *const i32>::from_r_2(offsets),
                )
                && eq_span::<i32, *const i32>(
                    &raw const (*it.arrow()).dead_breakpoints,
                    span::<i32, *const i32>::from_r_2(dead_breakpoints),
                )
            {
                // Rotate the cache entry to the front (for LRU).
                while !eq_wrap_iter::<CachedDebuggingCode>(it, begin) {
                    iter_swap_cached_debugging_code(it, it.sub(1));
                    __wrap_iter::<*mut CachedDebuggingCode>::dec(&raw mut it);
                }
                if matches!(for_debugging, ForDebugging::WithBreakpoints) {
                    // Re-install the code, in case it was replaced in the meantime.
                    NativeModule::reinstall_debug_code((*this).native_module, (*it.arrow()).code);
                }
                return (*it.arrow()).code;
            }
            __wrap_iter::<*mut CachedDebuggingCode>::inc(&raw mut it);
        }
        // Recompile the function with Liftoff, setting the new breakpoints.
        // Not thread-safe. The caller is responsible for locking {mutex}.
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module((*this).native_module));
        let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*env.module).functions,
            func_index as usize,
        );
        let wire_bytes = NativeModule::wire_bytes((*this).native_module);
        let body = FunctionBody::new(
            (*function).sig,
            (*function).code.offset(),
            wire_bytes.begin().offset((*function).code.offset() as isize),
            wire_bytes.begin().offset((*function).code.end_offset() as isize),
        );
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_sidetable = unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::new());
        // Debug side tables for stepping are generated lazily.
        let generate_debug_sidetable = matches!(for_debugging, ForDebugging::WithBreakpoints);
        rt::object!(
            WasmCompilationResult,
            result = execute_liftoff_compilation(
                &raw mut env,
                &raw const body,
                &LiftoffOptions {
                    func_index,
                    for_debugging,
                    counter_updates: NativeModule::counter_updates((*this).native_module),
                    detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                    breakpoints: offsets,
                    dead_breakpoints,
                    debug_sidetable: if generate_debug_sidetable {
                        &raw mut debug_sidetable
                    } else {
                        std::ptr::null_mut::<unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>()
                    },
                    max_steps: std::ptr::null_mut::<i32>(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                }
            )
        );
        // Liftoff compilation failure is a FATAL error. We rely on complete Liftoff
        // support for debugging.
        if !WasmCompilationResult::succeeded(result) {
            fatal!(
                c"Liftoff compilation failed: %s".as_ptr(),
                liftoff_bailout_reason_to_string((*result).bailout_reason)
            );
        }
        let mut new_code = NativeModule::publish_code(
            (*this).native_module,
            NativeModule::add_compiled_code((*this).native_module, result),
        );
        if generate_debug_sidetable {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).debug_side_tables_mutex));
            UnorderedMapDebugSideTable::emplace_debug_side_table(
                &raw mut (*this).debug_side_tables,
                &raw mut new_code,
                &raw mut debug_sidetable,
            );
        }
        // Insert new code into the cache. Insert before existing elements for LRU.
        {
            rt::temp!(t, UniqueArray<i32>);
            rt::temp!(t_2, UniqueArray<i32>);
            rt::temp!(t_3, CachedDebuggingCode);
            vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::insert_wrap_iter_2(
                &raw mut (*this).cached_debugging_code,
                __wrap_iter::<*const CachedDebuggingCode>::from_ptr(vector::<
                    CachedDebuggingCode,
                    allocator<CachedDebuggingCode>,
                >::begin_mut(
                    &raw mut (*this).cached_debugging_code
                )),
                {
                    let v = t_3.p();
                    (*v).func_index = func_index;
                    unique_copy_of::<i32, ConstVector<i32>, ConstVector<i32>>(t.p(), offsets);
                    UniqueArray::<i32, *const i32>::construct_2(&raw mut (*v).breakpoint_offsets, t.live());
                    unique_copy_of::<i32, ConstVector<i32>, ConstVector<i32>>(t_2.p(), dead_breakpoints);
                    UniqueArray::<i32, *const i32>::construct_2(&raw mut (*v).dead_breakpoints, t_2.live());
                    (*v).code = new_code;
                    t_3.live()
                },
            );
        }
        // Increase the ref count (for the cache entry).
        WasmCode::inc_ref(new_code);
        // Remove exceeding element.
        if vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::size(&raw const (*this).cached_debugging_code)
            > Self::MAX_CACHED_DEBUGGING_CODE
        {
            // Put the code in the surrounding CodeRefScope to delay deletion until
            // after the mutex is released.
            WasmCodeRefScope::add_ref(
                (*vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::back_mut(
                    &raw mut (*this).cached_debugging_code,
                ))
                .code,
            );
            WasmCode::dec_ref_on_live_code(
                (*vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::back_mut(
                    &raw mut (*this).cached_debugging_code,
                ))
                .code,
            );
            vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::pop_back_2(
                &raw mut (*this).cached_debugging_code,
            );
        }
        new_code
    }

    #[inline]
    pub unsafe fn set_breakpoint(this: *mut Self, func_index: i32, offset: i32, isolate: *mut Isolate) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        // Hold the mutex while modifying breakpoints, to ensure consistency when
        // multiple isolates set/remove breakpoints at the same time.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // offset == 0 indicates flooding and should not happen here.
        // Get the set of previously set breakpoints, to check later whether a new
        // breakpoint was actually added.
        let mut all_breakpoints = rt::room!(vector<i32, allocator<i32>>);
        Self::find_all_breakpoints(&raw mut all_breakpoints, this, func_index);
        let _all_breakpoints = rt::guard(&raw mut all_breakpoints);
        let isolate_data =
            UnorderedMapPerIsolateDebugData::index_copy_2(&raw mut (*this).per_isolate_data, &raw const isolate);
        let breakpoints = UnorderedMapI32VectorI32::index_copy(
            &raw mut (*isolate_data).breakpoints_per_function,
            &raw const func_index,
        );
        let mut insertion_point = lower_bound::<__wrap_iter<*mut i32>, i32>(
            vector::<i32, allocator<i32>>::begin_mut(breakpoints),
            vector::<i32, allocator<i32>>::end_mut(breakpoints),
            &raw const offset,
        );
        if !eq_wrap_iter::<i32>(insertion_point, vector::<i32, allocator<i32>>::end_mut(breakpoints))
            && *insertion_point.deref() == offset
        {
            // The breakpoint is already set for this isolate.
            return;
        }
        vector::<i32, allocator<i32>>::insert_copy(
            breakpoints,
            __wrap_iter::<*const i32>::from_ptr(insertion_point),
            &raw const offset,
        );
        // Find the insertion position within {all_breakpoints}.
        insertion_point = lower_bound::<__wrap_iter<*mut i32>, i32>(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut all_breakpoints),
            vector::<i32, allocator<i32>>::end_mut(&raw mut all_breakpoints),
            &raw const offset,
        );
        let breakpoint_exists =
            !eq_wrap_iter::<i32>(insertion_point, vector::<i32, allocator<i32>>::end_mut(&raw mut all_breakpoints))
                && *insertion_point.deref() == offset;
        if !breakpoint_exists {
            vector::<i32, allocator<i32>>::insert_copy(
                &raw mut all_breakpoints,
                __wrap_iter::<*const i32>::from_ptr(insertion_point),
                &raw const offset,
            );
        }
        let mut dead_breakpoints = rt::room!(vector<i32, allocator<i32>>);
        Self::dead_breakpoints(
            &raw mut dead_breakpoints,
            this,
            func_index,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut all_breakpoints).to_i32_vector(),
            isolate,
        );
        let _dead_breakpoints = rt::guard(&raw mut dead_breakpoints);
        let new_code = Self::recompile_liftoff_with_breakpoints(
            this,
            func_index,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut all_breakpoints).to_i32_vector(),
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut dead_breakpoints).to_i32_vector(),
        );
        Self::update_return_addresses(this, isolate, new_code, (*isolate_data).stepping_frame);
    }

    #[inline]
    pub unsafe fn find_all_breakpoints(ret: *mut vector<i32, allocator<i32>>, this: *mut Self, func_index: i32) {
        rt::object!(breakpoints = SetI32Allocator::construct());
        let mut begin = UnorderedMapPerIsolateDebugData::begin_mut(&raw mut (*this).per_isolate_data);
        let end = UnorderedMapPerIsolateDebugData::end_mut(&raw mut (*this).per_isolate_data);
        while !eq::<*mut Isolate, PerIsolateDebugData>(begin, end) {
            'next: {
                let data = begin.deref();
                let it = UnorderedMapI32VectorI32::find_mut(
                    &raw mut (*data).second.breakpoints_per_function,
                    &raw const func_index,
                );
                if eq::<i32, vector<i32, allocator<i32>>>(
                    it,
                    UnorderedMapI32VectorI32::end_mut(&raw mut (*data).second.breakpoints_per_function),
                ) {
                    break 'next;
                }
                let range = &raw mut (*it.arrow()).second;
                for offset in rt::values(
                    vector::<i32, allocator<i32>>::begin_mut(range).__i,
                    vector::<i32, allocator<i32>>::end_mut(range).__i,
                ) {
                    SetI32Allocator::insert_copy_i32(breakpoints, &raw const offset);
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodePerIsolateDebugData>>::inc(&raw mut begin);
        }
        *ret = vector::<i32, allocator<i32>>::with_first_first_i32(
            SetI32Allocator::begin_mut_2(breakpoints),
            SetI32Allocator::end_mut_2(breakpoints),
        );
    }

    #[inline]
    pub unsafe fn update_breakpoints(
        this: *mut Self,
        func_index: i32,
        breakpoints: Vector<i32>,
        isolate: *mut Isolate,
        stepping_frame: StackFrameId,
        dead_breakpoints: ConstVector<i32>,
    ) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        let new_code =
            Self::recompile_liftoff_with_breakpoints(this, func_index, breakpoints.to_i32_vector(), dead_breakpoints);
        Self::update_return_addresses(this, isolate, new_code, stepping_frame);
    }

    #[inline]
    pub unsafe fn flood_with_breakpoints(this: *mut Self, frame: *mut WasmFrame, return_location: ReturnLocation) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        // 0 is an invalid offset used to indicate flooding.
        // Generate an additional source position for the current byte offset.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let new_code: *mut WasmCode = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            Self::recompile_liftoff_with_breakpoints(
                this,
                WasmFrameSummary::function_index(FrameSummary::as_wasm(t.live())) as i32,
                array_vector_const::<i32, 1>(FLOODING_BREAKPOINTS.p()),
                ConstVector::<i32>::new(),
            )
        };
        Self::update_return_address(this, frame, new_code, return_location);
        (*UnorderedMapPerIsolateDebugData::index(
            &raw mut (*this).per_isolate_data,
            &mut StackFrame::isolate(frame as *const StackFrame),
        ))
        .stepping_frame = StackFrame::id(frame as *const StackFrame);
    }
}

/// 0 is an invalid offset used to indicate flooding.
pub static FLOODING_BREAKPOINTS: rt::Const<[i32; 1]> = rt::Const::new(rt::zeroed());

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn is_frame_blackboxed(this: *mut Self, frame: *mut WasmFrame) -> bool {
        let native_module = WasmFrame::native_module(frame);
        let summary: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            *FrameSummary::as_wasm(t.live())
        };
        let func_index = WasmFrameSummary::function_index(&raw const summary) as i32;
        let func_code = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*NativeModule::module(native_module)).functions,
            func_index as usize,
        ))
        .code;
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let script = DirectHandle::<Script>::with_object(
            cast::<Tagged<Script>, Tagged<Script>, Script, Script>(WasmFrame::script(frame)),
            isolate,
        );
        Debug::is_function_blackboxed(
            Isolate::debug(isolate),
            script,
            func_code.offset() as i32,
            func_code.end_offset() as i32,
        )
    }

    #[inline]
    pub unsafe fn prepare_step(this: *mut Self, frame: *mut WasmFrame) -> bool {
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let code = WasmFrame::wasm_code(frame);
        if !WasmCode::is_liftoff(code) {
            // Cannot step in TurboFan code.
            return false;
        }
        if Self::is_at_return(this, frame) {
            // Will return after this step.
            return false;
        }
        // Check if the frame is paused at a WasmDebugBreak builtin call, or waiting
        // for a call/trap to return.
        rt::local!(it = StackFrameIterator::construct(StackFrame::isolate(frame as *const StackFrame)));
        let mut last_builtin = builtin::NoBuiltinId;
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            if StackFrame::id(StackFrameIterator::frame(it)) == StackFrame::id(frame as *const StackFrame) {
                break;
            }
            last_builtin = if StackFrame::is_wasm_debug_break(StackFrameIterator::frame(it)) {
                Code::builtin_id(StackFrame::lookup_code(StackFrameIterator::frame(it)).arrow())
            } else {
                builtin::NoBuiltinId
            };
            StackFrameIterator::advance(it);
        }
        let return_location: ReturnLocation = if last_builtin == builtin::WasmDebugBreak {
            ReturnLocation::AfterBreakpoint
        } else {
            ReturnLocation::AfterWasmCall
        };
        Self::flood_with_breakpoints(this, frame, return_location);
        true
    }

    #[inline]
    pub unsafe fn prepare_step_out_to(this: *mut Self, frame: *mut WasmFrame) {
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let code = WasmFrame::wasm_code(frame);
        if !WasmCode::is_liftoff(code) {
            // Cannot step out to TurboFan code.
            return;
        }
        Self::flood_with_breakpoints(this, frame, ReturnLocation::AfterWasmCall);
    }

    #[inline]
    pub unsafe fn clear_stepping(this: *mut Self, frame: *mut WasmFrame) {
        // TODO(paolosev@microsoft.com) - Add support for breakpoints in Wasm
        // interpreter.
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let code = WasmFrame::wasm_code(frame);
        if !matches!(WasmCode::for_debugging(code), ForDebugging::ForStepping) {
            return;
        }
        let func_index = WasmCode::index(code);
        let mut breakpoints = rt::room!(vector<i32, allocator<i32>>);
        Self::find_all_breakpoints(&raw mut breakpoints, this, func_index);
        let _breakpoints = rt::guard(&raw mut breakpoints);
        let mut dead_breakpoint = Self::dead_breakpoint(
            this,
            frame,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut breakpoints).to_i32_vector(),
        );
        let dead_breakpoints: ConstVector<i32> = if dead_breakpoint == 0 {
            ConstVector::<i32>::new()
        } else {
            vector_of_with_size::<*mut i32, Vector<i32>>(&raw mut dead_breakpoint, 1).to_i32_vector()
        };
        let new_code = Self::recompile_liftoff_with_breakpoints(
            this,
            func_index,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut breakpoints).to_i32_vector(),
            dead_breakpoints,
        );
        Self::update_return_address(this, frame, new_code, ReturnLocation::AfterBreakpoint);
    }

    #[inline]
    pub unsafe fn clear_stepping_isolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = UnorderedMapPerIsolateDebugData::find_mut_ptr(&raw mut (*this).per_isolate_data, &raw const isolate);
        if !eq::<*mut Isolate, PerIsolateDebugData>(
            it,
            UnorderedMapPerIsolateDebugData::end_mut(&raw mut (*this).per_isolate_data),
        ) {
            (*it.arrow()).second.stepping_frame = NO_ID;
        }
    }

    #[inline]
    pub unsafe fn is_stepping(this: *mut Self, frame: *mut WasmFrame) -> bool {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        if matches!(Debug::last_step_action(Isolate::debug(isolate)), StepAction::StepInto)
            || Debug::break_on_next_function_call(Isolate::debug(isolate))
            || Debug::scheduled_break_on_function_call(Isolate::debug(isolate))
        {
            return true;
        }
        if matches!(Debug::last_step_action(Isolate::debug(isolate)), StepAction::StepNone) {
            return false;
        }
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = UnorderedMapPerIsolateDebugData::find_mut_ptr(&raw mut (*this).per_isolate_data, &raw const isolate);
        !eq::<*mut Isolate, PerIsolateDebugData>(
            it,
            UnorderedMapPerIsolateDebugData::end_mut(&raw mut (*this).per_isolate_data),
        ) && (*it.arrow()).second.stepping_frame == StackFrame::id(frame as *const StackFrame)
    }

    #[inline]
    pub unsafe fn remove_breakpoint(this: *mut Self, func_index: i32, position: i32, isolate: *mut Isolate) {
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        // Hold the mutex while modifying breakpoints, to ensure consistency when
        // multiple isolates set/remove breakpoints at the same time.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*NativeModule::module((*this).native_module)).functions,
            func_index as usize,
        );
        let offset = position.wrapping_sub((*function).code.offset() as i32);
        let isolate_data =
            UnorderedMapPerIsolateDebugData::index_copy_2(&raw mut (*this).per_isolate_data, &raw const isolate);
        let breakpoints = UnorderedMapI32VectorI32::index_copy(
            &raw mut (*isolate_data).breakpoints_per_function,
            &raw const func_index,
        );
        let insertion_point = lower_bound::<__wrap_iter<*mut i32>, i32>(
            vector::<i32, allocator<i32>>::begin_mut(breakpoints),
            vector::<i32, allocator<i32>>::end_mut(breakpoints),
            &raw const offset,
        );
        if eq_wrap_iter::<i32>(insertion_point, vector::<i32, allocator<i32>>::end_mut(breakpoints)) {
            return;
        }
        if *insertion_point.deref() != offset {
            return;
        }
        vector::<i32, allocator<i32>>::erase_ptr(breakpoints, __wrap_iter::<*const i32>::from_ptr(insertion_point));
        let mut remaining = rt::room!(vector<i32, allocator<i32>>);
        Self::find_all_breakpoints(&raw mut remaining, this, func_index);
        let _remaining = rt::guard(&raw mut remaining);
        // If the breakpoint is still set in another isolate, don't remove it.
        if binary_search::<__wrap_iter<*mut i32>, i32>(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut remaining),
            vector::<i32, allocator<i32>>::end_mut(&raw mut remaining),
            &raw const offset,
        ) {
            return;
        }
        let mut dead_breakpoints = rt::room!(vector<i32, allocator<i32>>);
        Self::dead_breakpoints(
            &raw mut dead_breakpoints,
            this,
            func_index,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut remaining).to_i32_vector(),
            isolate,
        );
        let _dead_breakpoints = rt::guard(&raw mut dead_breakpoints);
        Self::update_breakpoints(
            this,
            func_index,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut remaining),
            isolate,
            (*isolate_data).stepping_frame,
            vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut dead_breakpoints).to_i32_vector(),
        );
    }

    #[inline]
    pub unsafe fn remove_debug_side_tables(this: *mut Self, codes: ConstVector<*mut WasmCode>) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).debug_side_tables_mutex));
        for code in rt::values(codes.begin(), codes.end()) {
            UnorderedMapDebugSideTable::erase_k(
                &raw mut (*this).debug_side_tables,
                &raw const code as *const *const WasmCode,
            );
        }
    }

    #[inline]
    pub unsafe fn get_debug_side_table_if_exists(this: *const Self, code: *const WasmCode) -> *mut DebugSideTable {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).debug_side_tables_mutex));
        let it = UnorderedMapDebugSideTable::find(&raw const (*this).debug_side_tables, &raw const code);
        if eq_hash_const_iterator::<*const WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>(
            it,
            UnorderedMapDebugSideTable::end(&raw const (*this).debug_side_tables),
        ) {
            std::ptr::null_mut::<DebugSideTable>()
        } else {
            (*it.arrow()).second.get()
        }
    }

    #[inline]
    pub unsafe fn has_removed_breakpoints(
        removed: *const vector<i32, allocator<i32>>,
        remaining: *const vector<i32, allocator<i32>>,
    ) -> bool {
        for offset in rt::values(
            vector::<i32, allocator<i32>>::begin(removed).__i,
            vector::<i32, allocator<i32>>::end(removed).__i,
        ) {
            // Return true if we removed a breakpoint which is not part of remaining.
            if !binary_search::<__wrap_iter<*const i32>, i32>(
                vector::<i32, allocator<i32>>::begin(remaining),
                vector::<i32, allocator<i32>>::end(remaining),
                &raw const offset,
            ) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn remove_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Put the code ref scope outside of the mutex, so we don't unnecessarily
        // hold the mutex while freeing code.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let per_isolate_data_it =
            UnorderedMapPerIsolateDebugData::find_mut_ptr(&raw mut (*this).per_isolate_data, &raw const isolate);
        if eq::<*mut Isolate, PerIsolateDebugData>(
            per_isolate_data_it,
            UnorderedMapPerIsolateDebugData::end_mut(&raw mut (*this).per_isolate_data),
        ) {
            return;
        }
        rt::object!(
            removed_per_function = UnorderedMapI32VectorI32::construct_move(
                &raw mut (*per_isolate_data_it.arrow()).second.breakpoints_per_function
            )
        );
        UnorderedMapPerIsolateDebugData::erase(&raw mut (*this).per_isolate_data, per_isolate_data_it);
        let mut begin = UnorderedMapI32VectorI32::begin_mut(removed_per_function);
        let end = UnorderedMapI32VectorI32::end_mut(removed_per_function);
        while !eq::<i32, vector<i32, allocator<i32>>>(begin, end) {
            {
                let entry = begin.deref();
                let func_index = (*entry).first;
                let removed = &raw mut (*entry).second;
                let mut remaining = rt::room!(vector<i32, allocator<i32>>);
                Self::find_all_breakpoints(&raw mut remaining, this, func_index);
                let _remaining = rt::guard(&raw mut remaining);
                if Self::has_removed_breakpoints(removed, &raw const remaining) {
                    Self::recompile_liftoff_with_breakpoints(
                        this,
                        func_index,
                        vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut remaining).to_i32_vector(),
                        ConstVector::<i32>::new(),
                    );
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).debug_side_tables_mutex));
            result = result.wrapping_add(content_size_map_2::<
                *const WasmCode,
                unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
                HashPtr<*const WasmCode>,
            >(&raw const (*this).debug_side_tables));
            let mut begin = UnorderedMapDebugSideTable::begin(&raw const (*this).debug_side_tables);
            let end = UnorderedMapDebugSideTable::end(&raw const (*this).debug_side_tables);
            while !eq_hash_const_iterator::<*const WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>(
                begin, end,
            ) {
                let parts = begin.deref();
                let table = &raw const (*parts).second;
                result = result.wrapping_add(DebugSideTable::estimate_current_memory_consumption((*table).arrow()));
                __hash_map_const_iterator::<
                    __hash_const_iterator<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>,
                >::inc(&raw mut begin);
            }
        }
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
            result = result.wrapping_add(content_size::<CachedDebuggingCode>(&raw const (*this).cached_debugging_code));
            for code in rt::each(
                vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::begin(
                    &raw const (*this).cached_debugging_code,
                )
                .__i,
                vector::<CachedDebuggingCode, allocator<CachedDebuggingCode>>::end(
                    &raw const (*this).cached_debugging_code,
                )
                .__i,
            ) {
                result = result.wrapping_add(
                    UniqueArray::<i32, *const i32>::size(&raw const (*code).breakpoint_offsets)
                        .wrapping_add(UniqueArray::<i32, *const i32>::size(&raw const (*code).dead_breakpoints))
                        .wrapping_mul(size_of::<i32>()),
                );
            }
            result =
                result.wrapping_add(content_size_map_2::<*mut Isolate, PerIsolateDebugData, HashPtr<*mut Isolate>>(
                    &raw const (*this).per_isolate_data,
                ));
            let mut begin = UnorderedMapPerIsolateDebugData::begin(&raw const (*this).per_isolate_data);
            let end = UnorderedMapPerIsolateDebugData::end(&raw const (*this).per_isolate_data);
            while !eq_hash_const_iterator::<*mut Isolate, PerIsolateDebugData>(begin, end) {
                let parts = begin.deref();
                let data = &raw const (*parts).second;
                // Inlined handling of {PerIsolateDebugData}.
                result = result.wrapping_add(content_size_map_2::<i32, vector<i32, allocator<i32>>, hash<i32>>(
                    &raw const (*data).breakpoints_per_function,
                ));
                let mut begin_2 = UnorderedMapI32VectorI32::begin(&raw const (*data).breakpoints_per_function);
                let end_2 = UnorderedMapI32VectorI32::end(&raw const (*data).breakpoints_per_function);
                while !eq_hash_const_iterator::<i32, vector<i32, allocator<i32>>>(begin_2, end_2) {
                    let parts_2 = begin_2.deref();
                    let breakpoints = &raw const (*parts_2).second;
                    result = result.wrapping_add(content_size::<i32>(breakpoints));
                    __hash_map_const_iterator::<
                        __hash_const_iterator<*mut __hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>>,
                    >::inc(&raw mut begin_2);
                }
                __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodePerIsolateDebugData>>::inc(
                    &raw mut begin,
                );
            }
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_bool() {
            print_f(c"DebugInfo: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl FrameInspectionScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCodeRefScope::destroy(&raw mut (*this).wasm_code_ref_scope); }
}

impl DebugInfoImpl {
    #[inline]
    pub unsafe fn get_debug_side_table(this: *mut Self, code: *mut WasmCode) -> *const DebugSideTable {
        {
            // Only hold the mutex temporarily. We can't hold it while generating the
            // debug side table, because compilation takes the {NativeModule} lock.
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).debug_side_tables_mutex));
            let it = UnorderedMapDebugSideTable::find_mut(
                &raw mut (*this).debug_side_tables,
                &raw const code as *const *const WasmCode,
            );
            if !eq::<*const WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>(
                it,
                UnorderedMapDebugSideTable::end_mut(&raw mut (*this).debug_side_tables),
            ) {
                return (*it.arrow()).second.get();
            }
        }
        // Otherwise create the debug side table now.
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = generate_liftoff_debug_side_table(code));
        let ret_ = debug_side_table.get();
        // Check cache again, maybe another thread concurrently generated a debug
        // side table already.
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).debug_side_tables_mutex));
            let slot = UnorderedMapDebugSideTable::index_copy_wasm_code(
                &raw mut (*this).debug_side_tables,
                &raw const code as *const *const WasmCode,
            );
            if !eq_unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>(
                *slot,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return (*slot).get();
            }
            unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::assign_move_unique_ptr(
                slot,
                &raw mut debug_side_table,
            );
        }
        // Print the code together with the debug table, if requested.
        WasmCode::maybe_print(code);
        ret_
    }

    /// Get the value of a local (including parameters) or stack value. Stack
    /// values follow the locals in the same index space.
    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        debug_side_table: *const DebugSideTable,
        debug_side_table_entry: *const DebugSideTableEntry,
        index: i32,
        stack_frame_base: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        let value = DebugSideTable::find_value(debug_side_table, debug_side_table_entry, index);
        if EntryValue::is_constant(value) {
            match (*value).type_.base.kind() {
                ValueKind::I32 => {
                    return {
                        rt::local!(v = WasmValue::construct_from_i32((*value).i32_const));
                        *v
                    };
                }
                ValueKind::I64 => {
                    return {
                        rt::local!(v = WasmValue::construct_from_isize((*value).i32_const as isize));
                        *v
                    };
                }
                ValueKind::F32 => {
                    return {
                        rt::local!(
                            v = WasmValue::construct_from_float32(Float32::from_bits((*value).i32_const as u32))
                        );
                        *v
                    };
                }
                ValueKind::F64 => {
                    return {
                        rt::local!(
                            v = WasmValue::construct_from_float64(Float64::from_bits((*value).i32_const as usize))
                        );
                        *v
                    };
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if EntryValue::is_register(value) {
            let reg = LiftoffRegister::from_liftoff_code(*(*value).reg_code());
            let gp_addr = move |reg: Register| {
                debug_break_fp.wrapping_add(WasmDebugBreakFrameConstants::get_pushed_gp_register_offset(
                    reg.base.code() as i32
                ) as usize)
            };
            if reg.is_gp_pair() {
                let low_word = read_unaligned_value::<u32>(gp_addr(reg.low_gp()));
                let high_word = read_unaligned_value::<u32>(gp_addr(reg.high_gp()));
                return {
                    rt::local!(v = WasmValue::construct_from_usize(((high_word as usize) << 32) | low_word as usize));
                    *v
                };
            }
            if reg.is_gp() {
                if WASM_I32.eq((*value).type_) {
                    let addr: usize = gp_addr(reg.gp());
                    return {
                        rt::local!(v = WasmValue::construct_from_u32(read_unaligned_value::<u32>(addr)));
                        *v
                    };
                } else if WASM_I64.eq((*value).type_) {
                    return {
                        rt::local!(
                            v = WasmValue::construct_from_usize(read_unaligned_value::<usize>(gp_addr(reg.gp())))
                        );
                        *v
                    };
                } else if (*value).type_.base.is_ref() {
                    let obj = DirectHandle::<Object>::with_object_object(
                        TaggedObject::with_o(read_unaligned_value::<usize>(gp_addr(reg.gp()))),
                        isolate,
                    );
                    // TODO(jkummerow): Consider changing {value->type} to be a
                    // CanonicalValueType.
                    return {
                        rt::local!(
                            v = WasmValue::construct_with_ref(
                                obj,
                                WasmModule::canonical_type((*value).module, (*value).type_)
                            )
                        );
                        *v
                    };
                } else {
                    unreachable!();
                }
            }
            let code = reg.fp().base.code() as i32;
            let spilled_addr =
                debug_break_fp.wrapping_add(WasmDebugBreakFrameConstants::get_pushed_fp_register_offset(code) as usize);
            if WASM_F32.eq((*value).type_) {
                return {
                    rt::local!(v = WasmValue::construct_from_f32(read_unaligned_value::<f32>(spilled_addr)));
                    *v
                };
            } else if WASM_F64.eq((*value).type_) {
                return {
                    rt::local!(v = WasmValue::construct_from_f64(read_unaligned_value::<f64>(spilled_addr)));
                    *v
                };
            } else if WASM_S128.eq((*value).type_) {
                return {
                    rt::local!(
                        v = WasmValue::construct_from_simd128(Simd128::with_val_i8(read_unaligned_value_i8(
                            spilled_addr
                        )))
                    );
                    *v
                };
            } else {
                // All other cases should have been handled above.
                unreachable!();
            }
        }
        // Otherwise load the value from the stack.
        let stack_address = stack_frame_base.wrapping_sub(*(*value).stack_offset() as usize);
        match (*value).type_.base.kind() {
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
                let obj = DirectHandle::<Object>::with_object_object(
                    TaggedObject::with_o(read_unaligned_value::<usize>(stack_address)),
                    isolate,
                );
                {
                    rt::local!(
                        v = WasmValue::construct_with_ref(
                            obj,
                            WasmModule::canonical_type((*value).module, (*value).type_)
                        )
                    );
                    *v
                }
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
        this: *mut Self,
        isolate: *mut Isolate,
        new_code: *mut WasmCode,
        stepping_frame: StackFrameId,
    ) {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            'next: {
                let at_debug_break = StackFrame::is_wasm_debug_break(StackFrameIterator::frame(it));
                let mut at_trap = false;
                if at_debug_break {
                    at_trap = Code::builtin_id(StackFrame::lookup_code(StackFrameIterator::frame(it)).arrow())
                        == builtin::WasmTrapHandlerThrowTrap;
                    StackFrameIterator::advance(it);
                    check!(!StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"!it.done()");
                }
                if !StackFrame::is_wasm(StackFrameIterator::frame(it)) {
                    break 'next;
                }
                let frame = WasmFrame::cast(StackFrameIterator::frame(it));
                if WasmFrame::native_module(frame) != WasmCode::native_module(new_code) {
                    break 'next;
                }
                let code = WasmFrame::wasm_code(frame);
                if !WasmCode::is_liftoff(code) || WasmCode::index(code) != WasmCode::index(new_code) {
                    break 'next;
                }
                if StackFrame::id(frame as *const StackFrame) == stepping_frame {
                    break 'next;
                }
                let return_location: ReturnLocation = if at_debug_break && !at_trap {
                    ReturnLocation::AfterBreakpoint
                } else {
                    ReturnLocation::AfterWasmCall
                };
                Self::update_return_address(this, frame, new_code, return_location);
            }
            StackFrameIterator::advance(it);
        }
    }

    #[inline]
    pub unsafe fn update_return_address(
        this: *mut Self,
        frame: *mut WasmFrame,
        new_code: *mut WasmCode,
        return_location: ReturnLocation,
    ) {
        let summary: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            *FrameSummary::as_wasm(t.live())
        };
        // Only OSR-patch frames that are already running debugging code. The frame
        // layout of non-debugging Liftoff code is *not* identical to debugging
        // Liftoff code (debugging code spills register-held operand-stack slots in
        // OOL stubs and reserves a strictly larger frame), so resuming a
        // non-debugging frame in debugging code can write below SP and corrupt the
        // tagged-slot map.
        if matches!(WasmCode::for_debugging(WasmFrame::wasm_code(frame)), ForDebugging::NotForDebugging) {
            return;
        }
        let new_pc = find_new_pc(frame, new_code, WasmFrameSummary::code_offset(&raw const summary), return_location);
        *memory::<usize>(StackFrame::fp(frame as *const StackFrame).wrapping_sub(OSR_TARGET_OFFSET as usize)) = new_pc;
        // The frame position should still be the same after OSR.
    }

    #[inline]
    pub unsafe fn is_at_return(this: *mut Self, frame: *mut WasmFrame) -> bool {
        let summary: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            *FrameSummary::as_wasm(t.live())
        };
        let position = WasmFrameSummary::source_position(&raw const summary);
        let native_module = WasmFrame::native_module(frame);
        let opcode = *NativeModule::wire_bytes(native_module).index(position as usize);
        if opcode as i32 == EXPR_RETURN as i32 {
            return true;
        }
        // Another implicit return is at the last EXPR_END in the function body.
        let func_index = WasmFrameSummary::function_index(&raw const summary) as i32;
        let code = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*NativeModule::module(native_module)).functions,
            func_index as usize,
        ))
        .code;
        position as usize == code.end_offset().wrapping_sub(1) as usize
    }
}

impl PerIsolateDebugData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { breakpoints_per_function: UnorderedMapI32VectorI32::new(), stepping_frame: NO_ID }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapI32VectorI32::destroy_2(&raw mut (*this).breakpoints_per_function);
    }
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
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).func_index = (*other).func_index;
        UniqueArray::<i32, *const i32>::construct(
            &raw mut (*this).breakpoint_offsets,
            &raw mut (*other).breakpoint_offsets,
        );
        UniqueArray::<i32, *const i32>::construct(
            &raw mut (*this).dead_breakpoints,
            &raw mut (*other).dead_breakpoints,
        );
        (*this).code = (*other).code;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).func_index = (*other).func_index;
        UniqueArray::<i32, *const i32>::assign(
            &raw mut (*this).breakpoint_offsets,
            &raw mut (*other).breakpoint_offsets,
        );
        UniqueArray::<i32, *const i32>::assign(&raw mut (*this).dead_breakpoints, &raw mut (*other).dead_breakpoints);
        (*this).code = (*other).code;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniqueArray::<i32, *const i32>::destroy(&raw mut (*this).dead_breakpoints);
        UniqueArray::<i32, *const i32>::destroy(&raw mut (*this).breakpoint_offsets);
    }
}

rt::forward!(PerIsolateDebugData as New: new() -> Self = Self::new);
rt::forward!(PerIsolateDebugData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(CachedDebuggingCode as ConstructMove<*mut CachedDebuggingCode, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(CachedDebuggingCode as AssignMove<*mut CachedDebuggingCode, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(CachedDebuggingCode as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl DebugInfo {
    pub unsafe fn construct(this: *mut Self, native_module: *mut NativeModule) {
        (*this).impl_ = make_unique_debug_info_impl(native_module);
    }
}

rt::forward!(DebugInfo as ConstructCopy<*mut NativeModule>: construct_copy(this: *mut Self, native_module: *mut NativeModule) = Self::construct);

impl DebugInfo {
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<DebugInfoImpl, default_delete<DebugInfoImpl>>::destroy_2::<()>(&raw mut (*this).impl_);
    }
}

rt::forward!(DebugInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl DebugInfo {
    /// For the frame inspection methods below:
    /// {fp} is the frame pointer of the Liftoff frame, {debug_break_fp} that of
    /// the {WasmDebugBreak} frame (if any).
    pub unsafe fn get_num_locals(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        DebugInfoImpl::get_num_locals((*this).impl_.arrow(), pc, isolate)
    }

    pub unsafe fn get_local_value(
        this: *mut Self,
        local: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        DebugInfoImpl::get_local_value((*this).impl_.arrow(), local, pc, fp, debug_break_fp, isolate)
    }

    pub unsafe fn get_stack_depth(this: *mut Self, pc: usize, isolate: *mut Isolate) -> i32 {
        DebugInfoImpl::get_stack_depth((*this).impl_.arrow(), pc, isolate)
    }

    pub unsafe fn get_stack_value(
        this: *mut Self,
        index: i32,
        pc: usize,
        fp: usize,
        debug_break_fp: usize,
        isolate: *mut Isolate,
    ) -> WasmValue {
        DebugInfoImpl::get_stack_value((*this).impl_.arrow(), index, pc, fp, debug_break_fp, isolate)
    }

    pub unsafe fn get_function_at_address(this: *mut Self, pc: usize, isolate: *mut Isolate) -> *const WasmFunction {
        DebugInfoImpl::get_function_at_address((*this).impl_.arrow(), pc, isolate)
    }

    pub unsafe fn set_breakpoint(this: *mut Self, func_index: i32, offset: i32, current_isolate: *mut Isolate) {
        DebugInfoImpl::set_breakpoint((*this).impl_.arrow(), func_index, offset, current_isolate);
    }

    pub unsafe fn is_frame_blackboxed(this: *mut Self, frame: *mut WasmFrame) -> bool {
        DebugInfoImpl::is_frame_blackboxed((*this).impl_.arrow(), frame)
    }

    /// Returns true if we stay inside the passed frame (or a called frame) after
    /// the step. False if the frame will return after the step.
    pub unsafe fn prepare_step(this: *mut Self, frame: *mut WasmFrame) -> bool {
        DebugInfoImpl::prepare_step((*this).impl_.arrow(), frame)
    }

    pub unsafe fn prepare_step_out_to(this: *mut Self, frame: *mut WasmFrame) {
        DebugInfoImpl::prepare_step_out_to((*this).impl_.arrow(), frame);
    }

    pub unsafe fn clear_stepping(this: *mut Self, isolate: *mut Isolate) {
        DebugInfoImpl::clear_stepping_isolate((*this).impl_.arrow(), isolate);
    }

    /// Remove stepping code from a single frame; this is a performance
    /// optimization only, hitting debug breaks while not stepping and not at a set
    /// breakpoint would be unobservable otherwise.
    pub unsafe fn clear_stepping_wasm_frame(this: *mut Self, frame: *mut WasmFrame) {
        DebugInfoImpl::clear_stepping((*this).impl_.arrow(), frame);
    }

    pub unsafe fn is_stepping(this: *mut Self, frame: *mut WasmFrame) -> bool {
        DebugInfoImpl::is_stepping((*this).impl_.arrow(), frame)
    }

    pub unsafe fn remove_breakpoint(this: *mut Self, func_index: i32, offset: i32, current_isolate: *mut Isolate) {
        DebugInfoImpl::remove_breakpoint((*this).impl_.arrow(), func_index, offset, current_isolate);
    }

    pub unsafe fn remove_debug_side_tables(this: *mut Self, code: ConstVector<*mut WasmCode>) {
        DebugInfoImpl::remove_debug_side_tables((*this).impl_.arrow(), code);
    }

    /// Return the debug side table for the given code object, but only if it has
    /// already been created. This will never trigger generation of the table.
    pub unsafe fn get_debug_side_table_if_exists(this: *const Self, code: *const WasmCode) -> *mut DebugSideTable {
        DebugInfoImpl::get_debug_side_table_if_exists((*this).impl_.arrow(), code)
    }

    pub unsafe fn remove_isolate(this: *mut Self, isolate: *mut Isolate) {
        DebugInfoImpl::remove_isolate((*this).impl_.arrow(), isolate);
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        DebugInfoImpl::estimate_current_memory_consumption((*this).impl_.arrow())
    }
}

/// Return the next breakable position at or after {offset_in_func} in function
/// {func_index}, or 0 if there is none.
/// Note that 0 is never a breakable position in wasm, since the first byte
/// contains the locals count for the function.
pub unsafe fn find_next_breakable_position(
    native_module: *mut NativeModule,
    func_index: i32,
    offset_in_func: i32,
) -> i32 {
    rt::object!(
        zone = Zone::construct(WasmEngine::allocator(get_wasm_engine()), c"FindNextBreakablePosition".as_ptr())
    );
    let mut locals = BodyLocalDecls::new();
    let module_start = NativeModule::wire_bytes(native_module).begin();
    let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
        &raw const (*NativeModule::module(native_module)).functions,
        func_index as usize,
    );
    rt::object!(
        iterator = BytecodeIterator::construct_with_decls(
            module_start.offset((*func).code.offset() as isize),
            module_start.offset((*func).code.end_offset() as isize),
            &raw mut locals,
            zone
        )
    );
    if offset_in_func < 0 {
        return 0;
    }
    while BytecodeIterator::has_next(iterator) {
        'next: {
            if Decoder::pc_offset(iterator as *const Decoder) < offset_in_func as u32 {
                break 'next;
            }
            if !WasmOpcodes::is_breakable(BytecodeIterator::current(iterator)) {
                break 'next;
            }
            return Decoder::pc_offset(iterator as *const Decoder) as i32;
        }
        BytecodeIterator::next(iterator);
    }
    0
}

pub unsafe fn set_break_on_entry_flag(script: Tagged<Script>, enabled: bool) {
    if Script::break_on_entry(script.arrow()) == enabled {
        return;
    }
    Script::set_break_on_entry(script.arrow(), enabled);
    // Update the "break_on_entry" flag on all live instances.
    let weak_instance_list = Script::wasm_weak_instance_list(script.arrow());
    let isolate = Isolate::Current();
    let weak_instance_len = *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(weak_instance_list.arrow()));
    for i in 0..weak_instance_len {
        if WeakArrayList::get(weak_instance_list.arrow(), i).base.is_cleared_weak() {
            continue;
        }
        let instance = cast::<TaggedHeapObject, Tagged<WasmInstanceObject>, WasmInstanceObject, HeapObject>(
            WeakArrayList::get(weak_instance_list.arrow(), i).base.get_heap_object_weak(),
        );
        WasmTrustedInstanceData::set_break_on_entry(
            WasmInstanceObject::trusted_data(instance.arrow(), IsolateForSandbox::new::<Isolate>(isolate)).arrow(),
            enabled as u8,
        );
    }
}

impl WasmScript {
    pub unsafe fn set_break_point(
        script: DirectHandle<Script>,
        position: *mut i32,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        if *position < 0 {
            return false;
        }
        // Find the function for this breakpoint.
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let func_index = get_containing_wasm_function(module, *position as u32);
        if func_index < 0 {
            return false;
        }
        let func =
            vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, func_index as usize);
        let offset_in_func = (*position).wrapping_sub((*func).code.offset() as i32);
        let breakable_offset = find_next_breakable_position(
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            func_index,
            offset_in_func,
        );
        if breakable_offset == 0 {
            return false;
        }
        *position = ((*func).code.offset() as i32).wrapping_add(breakable_offset);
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
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let breakable_offset = find_next_breakable_position(
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            func_index,
            offset_in_func,
        );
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
        // Find the function for this breakpoint.
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let func =
            vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, func_index as usize);
        // Insert new break point into {wasm_breakpoint_infos} of the script.
        Self::add_breakpoint_to_info(script, ((*func).code.offset() as i32).wrapping_add(offset), break_point);
        DebugInfo::set_breakpoint(
            NativeModule::get_debug_info(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module)),
            func_index,
            offset,
            isolate,
        );
        true
    }
}

pub unsafe fn get_breakpoint_pos(break_point_info_or_undef: TaggedObject) -> i32 {
    if is_undefined_object(break_point_info_or_undef) {
        return MAX_INT;
    }
    BreakPointInfo::source_position(
        cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(break_point_info_or_undef).arrow(),
    )
}

pub unsafe fn find_breakpoint_info_insert_pos(breakpoint_infos: Tagged<FixedArray>, position: i32) -> i32 {
    // Find insert location via binary search, taking care of undefined values on
    // the right. {position} is either {ON_ENTRY_BREAKPOINT_POSITION} (which is -1),
    // or positive.
    let mut left: i32 = 0; // inclusive
    let mut right = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        breakpoint_infos.arrow() as *const FixedArrayBase
    )) as i32; // exclusive
    while right.wrapping_sub(left) > 1 {
        let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
        let mid_obj = <TaggedArrayBase<FixedArray, Object>>::get(
            breakpoint_infos.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            mid as u32,
        );
        if get_breakpoint_pos(mid_obj) <= position {
            left = mid;
        } else {
            right = mid;
        }
    }
    let left_pos = get_breakpoint_pos(<TaggedArrayBase<FixedArray, Object>>::get(
        breakpoint_infos.arrow() as *const TaggedArrayBase<FixedArray, Object>,
        left as u32,
    ));
    if left_pos < position { left.wrapping_add(1) } else { left }
}

pub unsafe fn has_breakpoint_at_position(script: Tagged<Script>, position: i32) -> bool {
    if !Script::has_wasm_breakpoint_infos(script.arrow()) {
        return false;
    }
    let breakpoint_infos = Script::wasm_breakpoint_infos(script.arrow());
    let pos = find_breakpoint_info_insert_pos(breakpoint_infos, position);
    pos < *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        breakpoint_infos.arrow() as *const FixedArrayBase
    )) as i32
        && get_breakpoint_pos(<TaggedArrayBase<FixedArray, Object>>::get(
            breakpoint_infos.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            pos as u32,
        )) == position
}

pub unsafe fn any_other_script_has_breakpoint_at_position(
    isolate: *mut Isolate,
    script: Tagged<Script>,
    native_module: *mut NativeModule,
    position: i32,
) -> bool {
    let wasm_scripts = Debug::wasm_scripts_with_break_points(Isolate::debug(isolate));
    if wasm_scripts.is_null() {
        return false;
    }
    let wasm_scripts_len =
        *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(wasm_scripts.arrow().arrow().arrow()));
    for i in 0..wasm_scripts_len {
        let mut raw_script = TaggedHeapObject::new();
        if !WeakArrayList::get(wasm_scripts.arrow().arrow().arrow(), i)
            .base
            .get_heap_object_with_result_weak(&raw mut raw_script)
        {
            continue;
        }
        let other_script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(raw_script);
        if other_script.base.base.eq(script.base.base) {
            continue;
        }
        if CppGCManagedPtr::<NativeModule>::raw(&mut rt::scoped(Script::wasm_native_module(other_script.arrow())).0)
            != native_module
        {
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
        if !Script::has_wasm_breakpoint_infos(script.arrow().arrow().arrow()) {
            return false;
        }
        let isolate = Isolate::Current();
        let breakpoint_infos = DirectHandle::<FixedArray>::with_object(
            Script::wasm_breakpoint_infos(script.arrow().arrow().arrow()),
            isolate,
        );
        let int_pos = find_breakpoint_info_insert_pos(breakpoint_infos.deref(), position);
        let pos = int_pos as u32;
        let breakpoint_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            breakpoint_infos.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        // Does a BreakPointInfo object already exist for this position?
        if pos == breakpoint_infos_len
            || get_breakpoint_pos(<TaggedArrayBase<FixedArray, Object>>::get(
                breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                pos,
            )) != position
        {
            return false;
        }
        let info = DirectHandle::<BreakPointInfo>::with_object(
            cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    pos,
                ),
            ),
            isolate,
        );
        BreakPointInfo::clear_break_point(isolate, info, break_point);
        // Check if there are no more breakpoints at this location.
        if BreakPointInfo::get_break_point_count(info.arrow().arrow().arrow(), isolate) == 0 {
            // Update array by moving breakpoints up one position.
            for i in pos..breakpoint_infos_len.wrapping_sub(1) {
                let entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i + 1,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    breakpoint_infos.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    entry,
                    DEFAULT_MODE,
                );
                if is_undefined_object(entry) {
                    break;
                }
            }
            // Make sure last array element is empty as a result.
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                breakpoint_infos.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                breakpoint_infos_len.wrapping_sub(1),
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            if BreakPoint::id(break_point.arrow().arrow().arrow()) == Debug::INSTRUMENTATION_ID {
                // Special handling for instrumentation breakpoints.
                set_break_on_entry_flag(script.deref(), false);
            } else {
                rt::scoped!(
                    CppGCManagedPtr<NativeModule>,
                    native_module = Script::wasm_native_module(script.arrow().arrow().arrow())
                );
                if !any_other_script_has_breakpoint_at_position(
                    isolate,
                    script.deref(),
                    CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
                    position,
                ) {
                    // Remove the breakpoint from DebugInfo and recompile.
                    let module =
                        NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
                    let func_index = get_containing_wasm_function(module, position as u32);
                    DebugInfo::remove_breakpoint(
                        NativeModule::get_debug_info(CppGCManagedPtr::<NativeModule>::arrow_mut(
                            &raw mut native_module,
                        )),
                        func_index,
                        position,
                        isolate,
                    );
                }
            }
        }
        true
    }

    pub unsafe fn clear_break_point_by_id(script: DirectHandle<Script>, breakpoint_id: i32) -> bool {
        if !Script::has_wasm_breakpoint_infos(script.arrow().arrow().arrow()) {
            return false;
        }
        let isolate = Isolate::Current();
        let breakpoint_infos = DirectHandle::<FixedArray>::with_object(
            Script::wasm_breakpoint_infos(script.arrow().arrow().arrow()),
            isolate,
        );
        // If the array exists, it should not be empty.
        let breakpoint_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            breakpoint_infos.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        let e = breakpoint_infos_len;
        while i < e {
            'next: {
                let obj = DirectHandle::<Object>::with_object_object(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    isolate,
                );
                if is_undefined_object(obj.deref_object()) {
                    break 'next;
                }
                let breakpoint_info =
                    cast::<DirectHandle<Object>, DirectHandle<BreakPointInfo>, BreakPointInfo, Object>(obj);
                let mut breakpoint = DirectHandle::<BreakPoint>::new();
                if BreakPointInfo::get_break_point_by_id(isolate, breakpoint_info, breakpoint_id)
                    .to_handle(&raw mut breakpoint)
                {
                    return Self::clear_break_point(
                        script,
                        BreakPointInfo::source_position(breakpoint_info.arrow().arrow().arrow()),
                        breakpoint,
                    );
                }
            }
            i += 1;
        }
        false
    }

    /// Remove all set breakpoints.
    pub unsafe fn clear_all_breakpoints(script: Tagged<Script>) {
        Script::set_wasm_breakpoint_infos(
            script.arrow(),
            <Tagged<FixedArray>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(Isolate::Current()).empty_fixed_array(),
            ),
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
        if Script::has_wasm_breakpoint_infos(script.arrow().arrow().arrow()) {
            breakpoint_infos = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(
                Script::wasm_breakpoint_infos(script.arrow().arrow().arrow()),
                isolate,
            );
        } else {
            breakpoint_infos = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                4,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            Script::set_wasm_breakpoint_infos(
                script.arrow().arrow().arrow(),
                breakpoint_infos.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Debug::record_wasm_script_with_breakpoints(Isolate::debug(isolate), script);
        }
        let insert_pos = find_breakpoint_info_insert_pos(breakpoint_infos.deref(), position);
        let breakpoint_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            breakpoint_infos.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        // If a BreakPointInfo object already exists for this position, add the new
        // breakpoint object and return.
        if insert_pos < breakpoint_infos_len as i32
            && get_breakpoint_pos(<TaggedArrayBase<FixedArray, Object>>::get(
                breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                insert_pos as u32,
            )) == position
        {
            let old_info = DirectHandle::<BreakPointInfo>::with_object(
                cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    insert_pos as u32,
                )),
                isolate,
            );
            BreakPointInfo::set_break_point(isolate, old_info, break_point);
            return;
        }
        // Enlarge break positions array if necessary.
        let need_realloc = !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
            breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            breakpoint_infos_len.wrapping_sub(1),
        ));
        let mut new_breakpoint_infos = breakpoint_infos;
        if need_realloc {
            new_breakpoint_infos = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                2u32.wrapping_mul(breakpoint_infos_len),
                AllocationType::Old,
                AllocationHint::new(),
            ));
            Script::set_wasm_breakpoint_infos(
                script.arrow().arrow().arrow(),
                new_breakpoint_infos.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Copy over the entries [0, insert_pos).
            for i in 0..insert_pos {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_breakpoint_infos.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ),
                    DEFAULT_MODE,
                );
            }
        }
        // Move elements [insert_pos, ...] up by one.
        let mut i = (breakpoint_infos_len as i32).wrapping_sub(1);
        while i >= insert_pos {
            'next: {
                let entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                );
                if is_undefined_object(entry) {
                    break 'next;
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_breakpoint_infos.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i.wrapping_add(1) as u32,
                    entry,
                    DEFAULT_MODE,
                );
            }
            i = i.wrapping_sub(1);
        }
        // Generate new BreakpointInfo.
        let breakpoint_info = Factory::new_break_point_info(Isolate::factory(isolate), position);
        BreakPointInfo::set_break_point(isolate, breakpoint_info, break_point);
        // Now insert new position at insert_pos.
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            new_breakpoint_infos.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            insert_pos as u32,
            TaggedObject::from_tagged_impl(breakpoint_info.deref().base.base),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn get_possible_breakpoints(
        native_module: *const NativeModule,
        start: *const Location,
        end: *const Location,
        locations: *mut vector<BreakLocation, allocator<BreakLocation>>,
    ) -> bool {
        let module = NativeModule::module(native_module);
        let functions = &raw const (*module).functions;
        if Location::get_line_number(start) != 0
            || Location::get_column_number(start) < 0
            || (!Location::is_empty(end)
                && (Location::get_line_number(end) != 0
                    || Location::get_column_number(end) < 0
                    || Location::get_column_number(end) < Location::get_column_number(start)))
        {
            return false;
        }
        // start_func_index, start_offset and end_func_index is inclusive.
        // end_offset is exclusive.
        // start_offset and end_offset are module-relative byte offsets.
        // We set strict to false because offsets may be between functions.
        let start_func_index = get_nearest_wasm_function(module, Location::get_column_number(start) as u32);
        if start_func_index < 0 {
            return false;
        }
        let start_offset = Location::get_column_number(start) as u32;
        let end_func_index: i32;
        let end_offset: u32;
        if Location::is_empty(end) {
            // Default: everything till the end of the Script.
            end_func_index = vector::<WasmFunction, allocator<WasmFunction>>::size(functions).wrapping_sub(1) as i32;
            end_offset = (*vector::<WasmFunction, allocator<WasmFunction>>::index(functions, end_func_index as usize))
                .code
                .end_offset();
        } else {
            // If end is specified: Use it and check for valid input.
            end_offset = Location::get_column_number(end) as u32;
            end_func_index = get_nearest_wasm_function(module, end_offset);
        }
        if start_func_index == end_func_index
            && start_offset
                > (*vector::<WasmFunction, allocator<WasmFunction>>::index(functions, end_func_index as usize))
                    .code
                    .end_offset()
        {
            return false;
        }
        rt::object!(
            zone = Zone::construct(WasmEngine::allocator(get_wasm_engine()), c"GetPossibleBreakpoints".as_ptr())
        );
        let module_start = NativeModule::wire_bytes(native_module).begin();
        let mut func_idx = start_func_index;
        while func_idx <= end_func_index {
            'next: {
                let func = vector::<WasmFunction, allocator<WasmFunction>>::index(functions, func_idx as usize);
                if (*func).code.length() == 0 {
                    break 'next;
                }
                let mut locals = BodyLocalDecls::new();
                rt::object!(
                    iterator = BytecodeIterator::construct_with_decls(
                        module_start.offset((*func).code.offset() as isize),
                        module_start.offset((*func).code.end_offset() as isize),
                        &raw mut locals,
                        zone
                    )
                );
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
                        if !WasmOpcodes::is_breakable(BytecodeIterator::current(iterator)) {
                            break 'next2;
                        }
                        vector::<BreakLocation, allocator<BreakLocation>>::emplace_back_6::<
                            i32,
                            u32,
                            BreakLocationType,
                            i32,
                            *mut u32,
                            BreakLocationType,
                        >(locations, 0, total_offset, BreakLocationType::CommonBreakLocation);
                    }
                    BytecodeIterator::next(iterator);
                }
            }
            func_idx = func_idx.wrapping_add(1);
        }
        true
    }
}

pub unsafe fn check_break_point(
    isolate: *mut Isolate,
    break_point: DirectHandle<BreakPoint>,
    frame_id: StackFrameId,
) -> bool {
    // The condition of another break point at the same position might have
    // disabled the debugger (e.g. an embedder that dispatches `debugger.disable`
    // synchronously from within the condition). Don't evaluate any further
    // conditions in that case, debug-evaluate requires an active debugger.
    if !Debug::is_active(Isolate::debug(isolate)) {
        return false;
    }
    if String::length(BreakPoint::condition(break_point.arrow().arrow().arrow()).arrow()) == 0 {
        return true;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let condition =
        DirectHandle::<String>::with_object(BreakPoint::condition(break_point.arrow().arrow().arrow()), isolate);
    let mut result = DirectHandle::<Object>::new();
    // The Wasm engine doesn't perform any sort of inlining.
    let inlined_jsframe_index: i32 = 0;
    let throw_on_side_effect = false;
    if !DebugEvaluate::local(isolate, frame_id, inlined_jsframe_index, condition, throw_on_side_effect, 0)
        .to_handle(&raw mut result)
    {
        Isolate::clear_exception(isolate);
        return false;
    }
    Object::boolean_value::<Isolate>(result.deref_object(), isolate)
}

impl WasmScript {
    /// Return an empty handle if no breakpoint is hit at that location, or a
    /// FixedArray with all hit breakpoint objects.
    pub unsafe fn check_break_points(
        isolate: *mut Isolate,
        script: DirectHandle<Script>,
        position: i32,
        frame_id: StackFrameId,
    ) -> MaybeDirectHandle<FixedArray> {
        if !Script::has_wasm_breakpoint_infos(script.arrow().arrow().arrow()) {
            return MaybeDirectHandle::new();
        }
        let breakpoint_infos = DirectHandle::<FixedArray>::with_object(
            Script::wasm_breakpoint_infos(script.arrow().arrow().arrow()),
            isolate,
        );
        let insert_pos = find_breakpoint_info_insert_pos(breakpoint_infos.deref(), position);
        if insert_pos
            >= *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                breakpoint_infos.arrow().arrow().arrow() as *const FixedArrayBase
            )) as i32
        {
            return MaybeDirectHandle::new();
        }
        let maybe_breakpoint_info = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                breakpoint_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                insert_pos as u32,
            ),
            isolate,
        );
        if is_undefined_object(maybe_breakpoint_info.deref_object()) {
            return MaybeDirectHandle::new();
        }
        let breakpoint_info =
            cast::<DirectHandle<Object>, DirectHandle<BreakPointInfo>, BreakPointInfo, Object>(maybe_breakpoint_info);
        if BreakPointInfo::source_position(breakpoint_info.arrow().arrow().arrow()) != position {
            return MaybeDirectHandle::new();
        }
        let break_points = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                BreakPointInfo::break_points(breakpoint_info.arrow().arrow().arrow()).base.base,
            ),
            isolate,
        );
        if !is_fixed_array(break_points.deref_object()) {
            if !check_break_point(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<BreakPoint>, BreakPoint, Object>(break_points),
                frame_id,
            ) {
                // A breakpoint that doesn't break mutes traps. (Rule enables the
                // "Never Pause Here" feature.)
                Debug::set_muted_wasm_location(Isolate::debug(isolate), script, position);
                return MaybeDirectHandle::new();
            }
            // If breakpoint does fire, clear any prior muting behavior.
            Debug::clear_muted_location(Isolate::debug(isolate));
            let break_points_hit = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                break_points_hit.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                break_points.deref_object(),
                DEFAULT_MODE,
            );
            return MaybeDirectHandle::from_direct_handle(break_points_hit);
        }
        let array = cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(break_points);
        let array_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase
        ));
        let break_points_hit = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            array_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut break_points_hit_count: u32 = 0;
        for i in 0..array_len {
            let break_point = DirectHandle::<BreakPoint>::with_object(
                cast::<TaggedObject, Tagged<BreakPoint>, BreakPoint, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            if check_break_point(isolate, break_point, frame_id) {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    break_points_hit.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
        FixedArray::right_trim(break_points_hit.arrow().arrow().arrow(), isolate, break_points_hit_count);
        MaybeDirectHandle::from_direct_handle(break_points_hit)
    }
}
