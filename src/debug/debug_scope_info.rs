// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-info.cc, src/debug/debug-scope-info.h

use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::unordered_map::{UnorderedMapI32Scope, eq};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_13,
    BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::logging::{
    check, check_eq_3, check_ge, check_lt, check_lt_2, check_not_null, cmp_le_impl_i32, v8_fatal,
};
use crate::src::base::memory::{
    read_unaligned_value_str, read_unaligned_value_str_2, write_unaligned_value, write_unaligned_value_2,
};
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_isize, checked_cast_i32_usize, checked_cast_u32_usize};
use crate::src::base::strong_alias::{ReportStatisticsMode, SafeHeapObjectSize};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, INT32_SIZE, InitializationFlag, LanguageMode, ScopeType,
    UINT32_SIZE, VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::copies::lib::iterator::distance_threaded_list_base_iterator;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{cast, checked_cast};
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_internalized_string_heap_object, is_script_heap_object, is_string_heap_object,
};
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{CompilationKind, Script};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program_scope_info;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapI32, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetI32, RawHashSetIteratorAstRawString, ne_2,
};

/// Structure holding deserialized variable information for debugger inspection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugVariableInfo {
    pub name: Tagged<InternalizedString>,
    pub location: VariableLocation,
    pub index: i32,
    pub mode: VariableMode,
    pub initializer_position: i32,
    pub is_synthetic: bool,
    pub is_receiver: bool,
    pub is_hole_initialization_elided: bool,
}

impl DebugVariableInfo {
    /// LINT.IfChange(VariableIsExport)
    #[inline]
    pub unsafe fn is_export(this: *const Self) -> bool { (*this).index > 0 }
}

/// Stack-allocated cursor for navigating and querying serialized scope trees
/// stored in DebugScriptScopeInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScriptScope {
    pub info: DirectHandle<DebugScriptScopeInfo>,
    pub scope_index: i32,
    pub offset: u32,
}

impl DebugScriptScope {
    /// Position & Type Accessors
    #[inline]
    pub unsafe fn info(self) -> DirectHandle<DebugScriptScopeInfo> { self.info }

    #[inline]
    pub unsafe fn scope_index(self) -> i32 { self.scope_index }

    #[inline]
    pub unsafe fn new(info: DirectHandle<DebugScriptScopeInfo>, scope_index: i32, offset: u32) -> Self {
        Self { info, scope_index, offset }
    }
}

// ===========================================================================
// ByteArray: numeric_data
// ===========================================================================
// +-------------------------------------------------------------------------+
// | Header (4 bytes):                                                       |
// |   int32_t scope_count                                                   |
// +-------------------------------------------------------------------------+
// | Offset Table (scope_count * 4 bytes):                                   |
// |   uint32_t scope_offsets[scope_count]                                   |
// +-------------------------------------------------------------------------+
// | Scope Record 0 (at scope_offsets[0]):                                   |
// |   +0: int32_t  start_position                                           |
// |   +4: int32_t  end_position                                             |
// |   +8: int32_t  parent_scope_index (-1 for root script scope)            |
// |  +12: uint32_t flags (ScopeType, IsHidden, needs_context, has_sibling, etc)|
// |  +16: int32_t  var_count                                                |
// |  --- Dynamic Optional Fields (present conditionally based on flags) --- |
// |  [+20: int32_t  next_sibling_index]        (if HasSiblingBit is set)    |
// |  [+..: int32_t  context_id]                (if NeedsContextBit is set)  |
// |  [+..: int32_t  receiver_allocation_info]  (if HasThisDeclBit is set)   |
// |  [+..: int32_t  arguments_allocation_info] (if HasArgumentsBit is set)  |
// |  [+..: int32_t + int32_t function_var]     (if HasFunctionVarBit is set)|
// |  --- Variables Array (var_count entries, 14 bytes each, packed) ---     |
// |  [DebugVariableEntry 0]:                                                |
// |     +0: int32_t  slot_index                                             |
// |     +4: uint16_t location_mode_flags                                    |
// |     +6: int32_t  initializer_position                                   |
// |    +10: int32_t  name_index (into string_table FixedArray)              |
// |  [DebugVariableEntry 1]...                                              |
// +-------------------------------------------------------------------------+
// | Scope Record 1 (at scope_offsets[1])...                                 |
// +-------------------------------------------------------------------------+

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeRecord {
    pub start_position: i32,
    pub end_position: i32,
    pub parent_scope_index: i32,
    pub flags: u32,
    /// The number of declarations in a single scope is not bounded by anything
    /// the parser enforces, so this routinely exceeds 2^16 for generated code.
    pub var_count: i32,
}

// Ensure ScopeRecord has no padding. Update when adding new fields.
const _: () = assert!(size_of::<ScopeRecord>() == 20);

/// Packed so that the entry stays 14 bytes instead of being padded to 16. The
/// struct is only ever read and written as a whole via
/// base::ReadUnalignedValue/base::write_unaligned_value, so the reduced alignment
/// is unobservable and no member address is ever taken.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugVariableEntry {
    pub slot_index_bytes: [u8; 4],
    pub location_mode_flags_bytes: [u8; 2],
    pub initializer_position_bytes: [u8; 4],
    pub name_index_bytes: [u8; 4],
}

impl DebugVariableEntry {
    /// Variable::index(): a context slot, a stack slot or a parameter index.
    /// Context and stack slots grow with the scope's variable count and do
    /// exceed 2^16. Negative values are meaningful: -1 for unallocated variables
    /// and for the receiver, and module imports use negative indices.
    #[inline(always)]
    pub unsafe fn slot_index(&self) -> *mut i32 { &raw const self.slot_index_bytes as *mut i32 }

    #[inline(always)]
    pub unsafe fn location_mode_flags(&self) -> *mut u16 { &raw const self.location_mode_flags_bytes as *mut u16 }

    #[inline(always)]
    pub unsafe fn initializer_position(&self) -> *mut i32 { &raw const self.initializer_position_bytes as *mut i32 }

    #[inline(always)]
    pub unsafe fn name_index(&self) -> *mut i32 { &raw const self.name_index_bytes as *mut i32 }
}

const _: () = assert!(size_of::<DebugVariableEntry>() == 14);

/// Encodes receiver, arguments, or function variable allocation info into a
/// 32-bit word:
/// - Bits 0..1: VariableAllocationInfo (NONE, STACK, CONTEXT, UNUSED)
/// - Bits 2..31: 30-bit signed slot/parameter index
///
/// In V8, stack-allocated receiver variables have parameter index -1 (allocated
/// via DeclarationScope::allocate_receiver). Therefore, the index field is
/// treated as a signed two's-complement integer, requiring sign-extension upon
/// decoding.
///
/// A 16-bit word is not enough: context slot indices are only bounded by the
/// number of variables in the scope, and DeclarationScope::allocate_locals()
/// deliberately allocates the function variable last, giving it the highest
/// index in its scope.
pub const ALLOC_INFO_INDEX_SHIFT: i32 = 2;

pub const MAX_ALLOC_INFO_INDEX: i32 = (1 << 29) - 1;

pub unsafe fn encode_alloc_info(info: VariableAllocationInfo, index: i32) -> i32 {
    // Deliberately a CHECK: silently truncating here would hand the debugger a
    // plausible-looking but wrong slot index.
    let _cmp = cmp_le_impl_i32(index, MAX_ALLOC_INFO_INDEX);
    rt::check!(_cmp, v8_fatal, c"index <= kMaxAllocInfoIndex");
    (((index as u32) << ALLOC_INFO_INDEX_SHIFT) | info as u32) as i32
}

pub unsafe fn decode_alloc_info(val: i32) -> pair<VariableAllocationInfo, i32> {
    // C++20 guarantees an arithmetic (sign-extending) shift for signed types.
    pair::with_u1(VariableAllocationInfo::from_raw(val & 3), val >> ALLOC_INFO_INDEX_SHIFT)
}

pub unsafe fn get_scope_count(info: Tagged<DebugScriptScopeInfo>) -> i32 {
    let bytes = DebugScriptScopeInfo::numeric_data(info.arrow());
    read_unaligned_value_str::<i32>(<PrimitiveArrayBase<ByteArray, u8>>::begin(
        bytes.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
    ))
}

pub unsafe fn get_scope_offset(info: Tagged<DebugScriptScopeInfo>, scope_index: i32) -> u32 {
    check_ge!(scope_index, 0, c"scope_index >= 0");
    check_lt!(scope_index, get_scope_count(info), c"scope_index < GetScopeCount(info)");
    let ptr = <PrimitiveArrayBase<ByteArray, u8>>::begin(
        DebugScriptScopeInfo::numeric_data(info.arrow()).arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
    )
    .offset(INT32_SIZE as isize)
    .offset(scope_index.wrapping_mul(UINT32_SIZE) as isize) as *const u8;
    read_unaligned_value_str::<u32>(ptr)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArrayWriter {
    pub cursor: usize,
}

impl ByteArrayWriter {
    #[inline]
    pub unsafe fn new(cursor: usize) -> Self { Self { cursor } }

    #[inline]
    pub unsafe fn write<T: Copy>(this: *mut Self, value: T) {
        write_unaligned_value::<T>((*this).cursor, value);
        (*this).cursor = (*this).cursor.wrapping_add(size_of::<T>());
    }

    #[inline]
    pub unsafe fn write_debug_variable_entry(this: *mut Self, value: DebugVariableEntry) {
        write_unaligned_value_2::<DebugVariableEntry>((*this).cursor, value);
        (*this).cursor = (*this).cursor.wrapping_add(size_of::<DebugVariableEntry>());
    }

    #[inline]
    pub unsafe fn write_scope_record(this: *mut Self, value: *const ScopeRecord) {
        write_unaligned_value_2::<ScopeRecord>((*this).cursor, *value);
        (*this).cursor = (*this).cursor.wrapping_add(size_of::<ScopeRecord>());
    }

    #[inline]
    pub unsafe fn cursor(self) -> usize { self.cursor }
}

impl DebugScriptScope {
    pub unsafe fn payload(this: *const Self) -> *const u8 {
        <PrimitiveArrayBase<ByteArray, u8>>::begin(
            DebugScriptScopeInfo::numeric_data((*this).info.arrow().arrow().arrow()).arrow()
                as *mut PrimitiveArrayBase<ByteArray, u8>,
        )
        .offset((*this).offset as isize)
    }

    pub unsafe fn flags(this: *const Self) -> u32 {
        read_unaligned_value_str_2::<ScopeRecord>(Self::payload(this)).flags
    }

    pub unsafe fn from_index(info: DirectHandle<DebugScriptScopeInfo>, scope_index: i32) -> Self {
        check_ge!(scope_index, 0, c"scope_index >= 0");
        check_lt!(scope_index, get_scope_count(info.deref()), c"scope_index < GetScopeCount(*info)");
        let offset = get_scope_offset(info.deref(), scope_index);
        Self::new(info, scope_index, offset)
    }

    /// Tree Navigation
    pub unsafe fn parent(this: *const Self) -> optional<Self> {
        let parent_idx = Self::parent_index(this);
        if parent_idx == -1 {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(Self::from_index((*this).info, parent_idx))
    }

    pub unsafe fn first_child(this: *const Self) -> optional<Self> {
        if !<BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(Self::flags(this)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(Self::from_index((*this).info, (*this).scope_index.wrapping_add(1)))
    }

    pub unsafe fn next_sibling(this: *const Self) -> optional<Self> {
        if !<BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(Self::flags(this)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let sibling_ptr = Self::payload(this).add(Self::next_sibling_offset(this));
        let sibling_idx = read_unaligned_value_str::<i32>(sibling_ptr);
        optional::from_v(Self::from_index((*this).info, sibling_idx))
    }

    pub unsafe fn start_position(this: *const Self) -> i32 {
        read_unaligned_value_str_2::<ScopeRecord>(Self::payload(this)).start_position
    }

    pub unsafe fn end_position(this: *const Self) -> i32 {
        read_unaligned_value_str_2::<ScopeRecord>(Self::payload(this)).end_position
    }

    /// Returns true if `position` lies within this scope.
    ///
    /// `is_closure_found` controls how strict we are about the end position:
    /// while the closure scope hasn't been determined yet we also accept
    /// `position == end_position()`, since nested arrow functions can share their
    /// end position with the function they are embedded in.
    pub unsafe fn contains_position(this: *const Self, position: i32, is_closure_found: bool) -> bool {
        // In case the closure scope hasn't been found yet, we are less strict about
        // recursing downwards. This might be the case for nested arrow functions
        // that have the same end position.
        let position_fits_end: bool =
            if is_closure_found { position < Self::end_position(this) } else { position <= Self::end_position(this) };
        // While we're evaluating a class, the calling function will have a class
        // context on the stack with a range that starts at Token::Class, and the
        // source position will also point to Token::Class. To identify the matching
        // scope we include start in the accepted range for class scopes.
        //
        // Similarly "with" scopes can already have bytecodes where the source
        // position points to the closing parenthesis with the "with" context
        // already pushed.
        let position_fits_start: bool = if Self::is_class_scope(this) || Self::is_with_scope(this) {
            Self::start_position(this) <= position
        } else {
            Self::start_position(this) < position
        };
        position_fits_start && position_fits_end
    }

    pub unsafe fn parent_index(this: *const Self) -> i32 {
        read_unaligned_value_str_2::<ScopeRecord>(Self::payload(this)).parent_scope_index
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType { <BitField<ScopeType, 0, 4>>::decode(Self::flags(this)) }

    /// Scope Predicates
    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::SCRIPT_SCOPE)
            || matches!(Self::scope_type(this), ScopeType::REPL_MODE_SCOPE)
    }

    pub unsafe fn is_function_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::FUNCTION_SCOPE)
    }

    pub unsafe fn is_block_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::BLOCK_SCOPE)
            || matches!(Self::scope_type(this), ScopeType::CLASS_SCOPE)
    }

    pub unsafe fn is_declaration_scope(this: *const Self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        <BitField<LanguageMode, 7, 1>>::decode::<{ <BitField<LanguageMode, 7, 1>>::MASK_LANGUAGE_MODE }>(Self::flags(
            this,
        ))
    }

    pub unsafe fn is_arrow_scope(this: *const Self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn is_class_scope(this: *const Self) -> bool { matches!(Self::scope_type(this), ScopeType::CLASS_SCOPE) }

    pub unsafe fn is_with_scope(this: *const Self) -> bool { matches!(Self::scope_type(this), ScopeType::WITH_SCOPE) }

    pub unsafe fn is_module_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::MODULE_SCOPE)
    }

    pub unsafe fn is_eval_scope(this: *const Self) -> bool { matches!(Self::scope_type(this), ScopeType::EVAL_SCOPE) }

    pub unsafe fn is_catch_scope(this: *const Self) -> bool { matches!(Self::scope_type(this), ScopeType::CATCH_SCOPE) }

    pub unsafe fn is_repl_mode_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::REPL_MODE_SCOPE)
    }

    pub unsafe fn is_hidden(this: *const Self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn has_this_declaration(this: *const Self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn has_this_reference(this: *const Self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn has_arguments(this: *const Self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn has_function_variable(this: *const Self) -> bool {
        <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    pub unsafe fn needs_context(this: *const Self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(Self::flags(this))
    }

    /// Chained offset calculation methods (private to DebugScriptScope).
    pub unsafe fn next_sibling_offset(this: *const Self) -> usize { size_of::<ScopeRecord>() }

    pub unsafe fn context_id_offset(this: *const Self) -> usize {
        Self::next_sibling_offset(this).wrapping_add(if <BitField<bool, 5, 1>>::decode::<
            { <BitField<bool, 5, 1>>::MASK_BOOL },
        >(Self::flags(this))
        {
            INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn receiver_info_offset(this: *const Self) -> usize {
        Self::context_id_offset(this).wrapping_add(if <BitField<bool, 14, 1>>::decode::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
        >(Self::flags(this))
        {
            INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn arguments_info_offset(this: *const Self) -> usize {
        Self::receiver_info_offset(this).wrapping_add(if <BitField<bool, 10, 1>>::decode::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
        >(Self::flags(this))
        {
            INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn function_variable_offset(this: *const Self) -> usize {
        Self::arguments_info_offset(this).wrapping_add(if <BitField<bool, 15, 1>>::decode::<
            { <BitField<bool, 15, 1>>::MASK_BOOL },
        >(Self::flags(this))
        {
            INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn variables_offset(this: *const Self) -> usize {
        Self::function_variable_offset(this).wrapping_add(if <BitField<bool, 16, 1>>::decode::<
            { <BitField<bool, 16, 1>>::MASK_BOOL },
        >(Self::flags(this))
        {
            2 * INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn record_size(this: *const Self) -> usize {
        Self::variables_offset(this)
            .wrapping_add((Self::variable_count(this) as usize).wrapping_mul(size_of::<DebugVariableEntry>()))
    }

    /// Context Info, returns a valid ID only when needs_context() == true.
    pub unsafe fn unique_id_in_script(this: *const Self) -> i32 {
        if !Self::needs_context(this) {
            return -3;
        }
        read_unaligned_value_str::<i32>(Self::payload(this).add(Self::context_id_offset(this)))
    }

    /// Special Variables Info
    /// Returns a pair of {VariableAllocationInfo, index}. When allocated, the
    /// second element represents the stack slot index or context slot index of the
    /// receiver variable (or -1 if none/unallocated).
    pub unsafe fn receiver_info(this: *const Self) -> pair<VariableAllocationInfo, i32> {
        if !Self::has_this_declaration(this) {
            return pair::with_u1(VariableAllocationInfo::NONE, -1);
        }
        decode_alloc_info(read_unaligned_value_str::<i32>(Self::payload(this).add(Self::receiver_info_offset(this))))
    }

    /// Returns a pair of {VariableAllocationInfo, index}. When allocated, the
    /// second element represents the stack slot index or context slot index of the
    /// arguments variable (or -1 if none/unallocated).
    pub unsafe fn arguments_info(this: *const Self) -> pair<VariableAllocationInfo, i32> {
        if !Self::has_arguments(this) {
            return pair::with_u1(VariableAllocationInfo::NONE, -1);
        }
        decode_alloc_info(read_unaligned_value_str::<i32>(Self::payload(this).add(Self::arguments_info_offset(this))))
    }

    pub unsafe fn function_variable_payload(this: *const Self) -> *const u8 {
        if !Self::has_function_variable(this) {
            return std::ptr::null::<u8>();
        }
        Self::payload(this).add(Self::function_variable_offset(this))
    }

    pub unsafe fn function_variable_info(this: *const Self) -> pair<VariableAllocationInfo, i32> {
        let ptr = Self::function_variable_payload(this);
        if ptr.is_null() {
            return pair::with_u1(VariableAllocationInfo::NONE, -1);
        }
        decode_alloc_info(read_unaligned_value_str::<i32>(ptr))
    }

    pub unsafe fn function_variable_name(this: *const Self) -> Tagged<InternalizedString> {
        let ptr = Self::function_variable_payload(this);
        if ptr.is_null() {
            return <Tagged<InternalizedString>>::new();
        }
        let name_index = read_unaligned_value_str::<i32>(ptr.offset(INT32_SIZE as isize));
        check_ge!(name_index, 0, c"name_index >= 0");
        check_lt_2!(
            name_index as u32,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                DebugScriptScopeInfo::string_table((*this).info.arrow().arrow().arrow()).arrow()
                    as *const FixedArrayBase
            )),
            c"static_cast<uint32_t>(name_index) < info_->string_table()->length().value()"
        );
        checked_cast::<
            TaggedObject,
            Tagged<InternalizedString>,
            InternalizedString,
            Object,
            (),
            (),
            (),
            (),
            (),
            (),
            false,
        >(<TaggedArrayBase<FixedArray, Object>>::get(
            DebugScriptScopeInfo::string_table((*this).info.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            name_index as u32,
        ))
    }

    /// Local Variables Info
    pub unsafe fn variable_count(this: *const Self) -> i32 {
        read_unaligned_value_str_2::<ScopeRecord>(Self::payload(this)).var_count
    }

    pub unsafe fn variables_payload(this: *const Self) -> *const u8 {
        Self::payload(this).add(Self::variables_offset(this))
    }

    pub unsafe fn variable(this: *const Self, index: i32) -> DebugVariableInfo {
        check_ge!(index, 0, c"index >= 0");
        check_lt!(index, Self::variable_count(this), c"index < variable_count()");
        let entry_ptr =
            Self::variables_payload(this).add((index as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        let mut entry = read_unaligned_value_str_2::<DebugVariableEntry>(entry_ptr);
        check_ge!(entry.name_index().read_unaligned(), 0, c"entry.name_index >= 0");
        check_lt_2!(
            entry.name_index().read_unaligned() as u32,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                DebugScriptScopeInfo::string_table((*this).info.arrow().arrow().arrow()).arrow()
                    as *const FixedArrayBase
            )),
            c"static_cast<uint32_t>(entry.name_index) < info_->string_table()->length().value()"
        );
        let name = checked_cast::<
            TaggedObject,
            Tagged<InternalizedString>,
            InternalizedString,
            Object,
            (),
            (),
            (),
            (),
            (),
            (),
            false,
        >(<TaggedArrayBase<FixedArray, Object>>::get(
            DebugScriptScopeInfo::string_table((*this).info.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            entry.name_index().read_unaligned() as u32,
        ));
        DebugVariableInfo {
            name,
            location: BitField::<VariableLocation, 0, 4, u16>::decode::<
                { BitField::<VariableLocation, 0, 4, u16>::MASK_VARIABLE_LOCATION },
                { BIT_FIELD_SHIFT_0 },
            >(entry.location_mode_flags().read_unaligned()),
            index: entry.slot_index().read_unaligned(),
            mode: BitField::<VariableMode, 4, 4, u16>::decode::<
                { BitField::<VariableMode, 4, 4, u16>::MASK_VARIABLE_MODE },
                { BIT_FIELD_SHIFT_4 },
            >(entry.location_mode_flags().read_unaligned()),
            initializer_position: entry.initializer_position().read_unaligned(),
            is_synthetic: BitField::<bool, 8, 1, u16>::decode::<{ BitField::<bool, 8, 1, u16>::MASK_BOOL }>(
                entry.location_mode_flags().read_unaligned(),
            ),
            is_receiver: BitField::<bool, 9, 1, u16>::decode::<{ BitField::<bool, 9, 1, u16>::MASK_BOOL }>(
                entry.location_mode_flags().read_unaligned(),
            ),
            is_hole_initialization_elided: BitField::<bool, 10, 1, u16>::decode::<
                { BitField::<bool, 10, 1, u16>::MASK_BOOL },
            >(entry.location_mode_flags().read_unaligned()),
        }
    }
}

pub unsafe fn serialize_debug_script_scope_info(
    isolate: *mut Isolate,
    script_scope: *mut DeclarationScope,
) -> Handle<DebugScriptScopeInfo> {
    let zone = Scope::zone(script_scope as *const Scope);
    let mut string_table = ZoneVector::<*const AstRawString>::new(zone);
    rt::object!(string_map = ZoneAbslFlatHashMapI32::construct(zone, 0));
    let get_or_insert_string = {
        let string_table = &raw mut string_table;
        move |mut raw_name: *const AstRawString| -> i32 {
            check_not_null!(raw_name, c"(raw_name) != nullptr");
            let it = RawHashSetI32::find_mut::<
                *const AstRawString,
                map_slot_type<*const AstRawString, i32>,
                FlatHashMapPolicyBase,
            >(&raw mut (*string_map).base.base.base, &raw const raw_name);
            if ne_2::<
                FlatHashMapPolicy<*const AstRawString, i32>,
                HashEqHash<*const AstRawString>,
                HashEqEq<*const AstRawString>,
                pair<*const AstRawString, i32>,
                map_slot_type<*const AstRawString, i32>,
            >(
                &raw const it,
                &RawHashSetI32::end_mut::<map_slot_type<*const AstRawString, i32>>(
                    &raw mut (*string_map).base.base.base,
                ),
            ) {
                return (*RawHashSetIteratorAstRawString::arrow(&raw const it)).second;
            }
            let mut index = checked_cast_i32_usize(ZoneVector::<*const AstRawString>::size(string_table));
            RawHashSetI32::emplace::<*mut i32, FlatHashMapPolicyBase>(
                &raw mut (*string_map).base.base.base,
                &raw mut raw_name,
                &raw mut index,
            );
            ZoneVector::<*const AstRawString>::push_back_copy(string_table, &raw const raw_name);
            index
        }
    };
    rt::scoped!(
        vector<*mut Scope, allocator<*mut Scope>>,
        all_scopes = vector::<*mut Scope, allocator<*mut Scope>>::new()
    );
    rt::scoped!(UnorderedMapI32Scope, scope_to_index = UnorderedMapI32Scope::new());
    let mut collect = SerializeDebugScriptScopeInfoClosure {
        all_scopes: &raw mut all_scopes,
        scope_to_index: &raw mut scope_to_index,
    };
    SerializeDebugScriptScopeInfoClosure::call(&raw const collect, &raw mut collect, script_scope as *mut Scope);
    let scope_to_index = &raw mut scope_to_index;
    let find_scope_index = move |s: *mut Scope| -> i32 {
        if s.is_null() {
            return -1;
        }
        let it = UnorderedMapI32Scope::find_mut(scope_to_index, &raw const s);
        if !eq::<*mut Scope, i32>(it, UnorderedMapI32Scope::end_mut(scope_to_index)) {
            (*it.arrow()).second
        } else {
            -1
        }
    };
    // Stage 1: Pre-calculate exact required byte size and scope offsets.
    let mut total_size = (INT32_SIZE as usize).wrapping_add(
        vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes).wrapping_mul(UINT32_SIZE as usize),
    );
    rt::scoped!(vector<u32, allocator<u32>>, offsets = vector::<u32, allocator<u32>>::new());
    vector::<u32, allocator<u32>>::reserve(
        &raw mut offsets,
        vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes),
    );
    let mut i: usize = 0;
    while i < vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes) {
        vector::<u32, allocator<u32>>::push_back_move(&raw mut offsets, checked_cast_u32_usize(total_size));
        total_size = total_size.wrapping_add(size_of::<ScopeRecord>());
        if find_scope_index(Scope::sibling(*vector::<*mut Scope, allocator<*mut Scope>>::index_mut(
            &raw mut all_scopes,
            i,
        ))) != -1
        {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if Scope::needs_context(*vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i)) {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if Scope::is_declaration_scope(*vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i))
            && DeclarationScope::has_this_declaration(Scope::as_declaration_scope_mut(*vector::<
                *mut Scope,
                allocator<*mut Scope>,
            >::index_mut(
                &raw mut all_scopes, i
            )))
        {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if Scope::is_declaration_scope(*vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i))
            && !DeclarationScope::arguments(Scope::as_declaration_scope_mut(
                *vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i),
            ))
            .is_null()
        {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if Scope::is_declaration_scope(*vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i))
            && !DeclarationScope::function_var(Scope::as_declaration_scope_mut(*vector::<
                *mut Scope,
                allocator<*mut Scope>,
            >::index_mut(
                &raw mut all_scopes, i
            )))
            .is_null()
        {
            total_size = total_size.wrapping_add((2 * INT32_SIZE) as usize);
        }
        let var_count = checked_cast_i32_isize(distance_threaded_list_base_iterator(
            <ThreadedListBase<Variable>>::begin_mut(Scope::locals(
                *vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i),
            )),
            <ThreadedListBase<Variable>>::end_mut(Scope::locals(
                *vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i),
            )),
        ));
        total_size = total_size.wrapping_add((var_count as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        i += 1;
    }
    // Stage 2: Allocate a ByteArray and write directly into it with
    // ByteArrayWriter.
    let byte_array = FactoryBase::<Factory>::new_byte_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        checked_cast_u32_usize(total_size),
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    let mut header_writer = ByteArrayWriter::new(<PrimitiveArrayBase<ByteArray, u8>>::begin(
        byte_array.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
    ) as usize);
    ByteArrayWriter::write::<i32>(
        &raw mut header_writer,
        checked_cast_i32_usize(vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes)),
    );
    let mut i: usize = 0;
    while i < vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes) {
        ByteArrayWriter::write::<u32>(
            &raw mut header_writer,
            *vector::<u32, allocator<u32>>::index_mut(&raw mut offsets, i),
        );
        i += 1;
    }
    let mut i: usize = 0;
    while i < vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes) {
        let record = (<PrimitiveArrayBase<ByteArray, u8>>::begin(
            byte_array.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        ) as usize)
            .wrapping_add(*vector::<u32, allocator<u32>>::index_mut(&raw mut offsets, i) as usize);
        let scope = *vector::<*mut Scope, allocator<*mut Scope>>::index_mut(&raw mut all_scopes, i);
        let next_sibling: i32 = find_scope_index(Scope::sibling(scope));
        let has_sibling = next_sibling != -1;
        let needs_context = Scope::needs_context(scope);
        let mut has_this_decl = false;
        let mut has_arguments = false;
        let mut has_function_var = false;
        let mut flags: u32 = 0;
        flags = <BitField<ScopeType, 0, 4>>::update::<{ <BitField<ScopeType, 0, 4>>::MASK_SCOPE_TYPE }, 0, 0>(
            flags,
            Scope::scope_type(scope),
        );
        flags = <BitField<bool, 4, 1>>::update::<{ <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0>(
            flags,
            !Scope::inner_scope(scope).is_null(),
        );
        flags = <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0>(
            flags,
            has_sibling,
        );
        flags = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0>(
            flags,
            Scope::is_hidden(scope),
        );
        flags = <BitField<LanguageMode, 7, 1>>::update_language_mode::<
            { <BitField<LanguageMode, 7, 1>>::MASK_LANGUAGE_MODE },
            { BIT_FIELD_SHIFT_7 },
        >(flags, Scope::language_mode(scope));
        flags = <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_8 }, 0>(
            flags,
            Scope::is_declaration_scope(scope),
        );
        flags = <BitField<bool, 11, 1>>::update::<{ <BitField<bool, 11, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_11 }, 0>(
            flags,
            Scope::has_this_reference(scope),
        );
        flags = <BitField<bool, 14, 1>>::update::<{ <BitField<bool, 14, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_14 }, 0>(
            flags,
            needs_context,
        );
        if Scope::is_declaration_scope(scope) {
            let decl_scope = Scope::as_declaration_scope_mut(scope);
            has_this_decl = DeclarationScope::has_this_declaration(decl_scope);
            has_arguments = !DeclarationScope::arguments(decl_scope).is_null();
            has_function_var = !DeclarationScope::function_var(decl_scope).is_null();
            flags = <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0>(
                flags,
                DeclarationScope::is_arrow_scope(decl_scope),
            );
            flags = <BitField<bool, 10, 1>>::update::<{ <BitField<bool, 10, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_10 }, 0>(
                flags,
                has_this_decl,
            );
            flags = <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_12 }, 0>(
                flags,
                DeclarationScope::has_simple_parameters(decl_scope),
            );
            flags = <BitField<bool, 13, 1>>::update::<{ <BitField<bool, 13, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_13 }, 0>(
                flags,
                DeclarationScope::sloppy_eval_can_extend_vars(decl_scope),
            );
        }
        flags = <BitField<bool, 15, 1>>::update::<{ <BitField<bool, 15, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_15 }, 0>(
            flags,
            has_arguments,
        );
        flags = <BitField<bool, 16, 1>>::update::<{ <BitField<bool, 16, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_16 }, 0>(
            flags,
            has_function_var,
        );
        let var_count = checked_cast_i32_isize(distance_threaded_list_base_iterator(
            <ThreadedListBase<Variable>>::begin_mut(Scope::locals(scope)),
            <ThreadedListBase<Variable>>::end_mut(Scope::locals(scope)),
        ));
        let parent_scope_index: i32 = find_scope_index(Scope::outer_scope(scope));
        let mut writer = ByteArrayWriter::new(record);
        ByteArrayWriter::write_scope_record(
            &raw mut writer,
            &ScopeRecord {
                start_position: Scope::start_position(scope),
                end_position: Scope::end_position(scope),
                parent_scope_index,
                flags,
                var_count,
            },
        );
        if has_sibling {
            ByteArrayWriter::write::<i32>(&raw mut writer, next_sibling);
        }
        if needs_context {
            // We only need the context ID to match DebugScopeInfo against runtime
            // ScopeInfo. V8 omits runtime ScopeInfo for any scope that doesn't need a
            // context so we don't need to waste the bytes.
            ByteArrayWriter::write::<i32>(&raw mut writer, Scope::unique_id_in_script(scope));
        }
        if has_this_decl {
            let var = DeclarationScope::receiver(Scope::as_declaration_scope_mut(scope));
            let info: VariableAllocationInfo = if matches!(Variable::location(var), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            ByteArrayWriter::write::<i32>(&raw mut writer, encode_alloc_info(info, Variable::index(var)));
        }
        if has_arguments {
            let var = DeclarationScope::arguments(Scope::as_declaration_scope_mut(scope));
            let info: VariableAllocationInfo = if matches!(Variable::location(var), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            ByteArrayWriter::write::<i32>(&raw mut writer, encode_alloc_info(info, Variable::index(var)));
        }
        if has_function_var {
            let var = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
            let info: VariableAllocationInfo = if matches!(Variable::location(var), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            ByteArrayWriter::write::<i32>(&raw mut writer, encode_alloc_info(info, Variable::index(var)));
            let name_index: i32 = get_or_insert_string(Variable::raw_name(var));
            ByteArrayWriter::write::<i32>(&raw mut writer, name_index);
        }
        let range = Scope::locals(scope);
        let mut begin = <ThreadedListBase<Variable>>::begin_mut(range);
        let end = <ThreadedListBase<Variable>>::end_mut(range);
        while !begin.eq(end) {
            let var = *<ThreadedListBaseIterator<Variable>>::deref(&raw mut begin);
            // Variables declared in locals() must be statically allocated (or
            // unallocated if unused). They must never require dynamic lookup against
            // an outer context (e.g. VariableLocation::LOOKUP), which would indicate
            // dependence on outer runtime scopes such as WithScopes.
            let raw = Variable::raw_name(var);
            // LINT.IfChange(variable_is_synthetic)
            // Keep in sync with ScopeInfo::variable_is_synthetic() in
            // src/objects/scope-info.cc.
            let is_synthetic = !raw.is_null()
                && (AstRawString::is_empty(raw)
                    || AstRawString::first_character(raw) == b'.' as u16
                    || AstRawString::is_private_name(raw)
                    || AstRawString::is_one_byte_equal_to(raw, c"this".as_ptr()));
            // LINT.ThenChange(/src/objects/scope-info.cc:variable_is_synthetic)
            // LINT.IfChange(VariableIsReceiver)
            // Keep in sync with Variable::is_receiver() in src/ast/variables.h.
            // Variable::is_receiver() asserts is_parameter() in debug builds.
            let is_receiver = Variable::is_parameter(var) && Variable::is_receiver(var);
            // LINT.ThenChange(/src/ast/variables.h:VariableIsReceiver)
            let is_hole_initialization_elided =
                matches!(Variable::initialization_flag(var), InitializationFlag::NeedsInitialization)
                    && !Variable::binding_needs_init(var);
            let mut var_flags: u16 = 0;
            var_flags = BitField::<VariableLocation, 0, 4, u16>::update::<
                { BitField::<VariableLocation, 0, 4, u16>::MASK_VARIABLE_LOCATION },
                { BIT_FIELD_SHIFT_0 },
            >(var_flags, Variable::location(var));
            var_flags = BitField::<VariableMode, 4, 4, u16>::update::<
                { BitField::<VariableMode, 4, 4, u16>::MASK_VARIABLE_MODE },
                { BIT_FIELD_SHIFT_4 },
            >(var_flags, Variable::mode(var));
            var_flags = BitField::<bool, 8, 1, u16>::update::<
                { BitField::<bool, 8, 1, u16>::MASK_BOOL },
                { BIT_FIELD_SHIFT_8 },
            >(var_flags, is_synthetic);
            var_flags = BitField::<bool, 9, 1, u16>::update::<
                { BitField::<bool, 9, 1, u16>::MASK_BOOL },
                { BIT_FIELD_SHIFT_9 },
            >(var_flags, is_receiver);
            var_flags = BitField::<bool, 10, 1, u16>::update::<
                { BitField::<bool, 10, 1, u16>::MASK_BOOL },
                { BIT_FIELD_SHIFT_10 },
            >(var_flags, is_hole_initialization_elided);
            ByteArrayWriter::write_debug_variable_entry(&raw mut writer, {
                let mut v = rt::room!(DebugVariableEntry);
                *v.slot_index() = Variable::index(var);
                *v.location_mode_flags() = var_flags;
                *v.initializer_position() = Variable::initializer_position(var);
                *v.name_index() = get_or_insert_string(Variable::raw_name(var));
                v
            });
            <ThreadedListBaseIterator<Variable>>::inc(&raw mut begin);
        }
        let expected_size: usize = (if i + 1 < vector::<*mut Scope, allocator<*mut Scope>>::size(&raw const all_scopes)
        {
            *vector::<u32, allocator<u32>>::index_mut(&raw mut offsets, i + 1) as usize
        } else {
            total_size
        })
        .wrapping_sub(*vector::<u32, allocator<u32>>::index_mut(&raw mut offsets, i) as usize);
        check_eq_3!(writer.cursor(), record.wrapping_add(expected_size), c"writer.cursor() == record + expected_size");
        i += 1;
    }
    let final_string_table: DirectHandle<FixedArray> =
        if ZoneVector::<*const AstRawString>::empty(&raw const string_table) {
            DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            let string_count = checked_cast_u32_usize(ZoneVector::<*const AstRawString>::size(&raw const string_table));
            let table = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string_count,
                AllocationType::Old,
                AllocationHint::new(),
            );
            for i in 0..string_count {
                let str_ = DirectHandle::<InternalizedString>::from_handle(AstRawString::string(*ZoneVector::<
                    *const AstRawString,
                >::index_mut(
                    &raw mut string_table,
                    i as usize,
                )));
                check!(is_internalized_string_heap_object(str_.deref().base), c"IsInternalizedString(*str)");
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(str_.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            DirectHandle::<FixedArray>::from_handle(table)
        };
    Factory::new_debug_script_scope_info(
        Isolate::factory(isolate),
        DirectHandle::<ByteArray>::from_handle(byte_array),
        final_string_table,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfoClosure {
    pub all_scopes: *mut vector<*mut Scope, allocator<*mut Scope>>,
    pub scope_to_index: *mut UnorderedMapI32Scope,
}

impl SerializeDebugScriptScopeInfoClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, self_: *mut Self, mut scope: *mut Scope) {
        let mut index = checked_cast_i32_usize(vector::<*mut Scope, allocator<*mut Scope>>::size((*this).all_scopes));
        vector::<*mut Scope, allocator<*mut Scope>>::push_back_copy((*this).all_scopes, scope);
        UnorderedMapI32Scope::emplace::<*mut *mut Scope, *mut i32, *mut *mut Scope, *mut i32, *mut Scope, i32>(
            (*this).scope_to_index,
            &raw mut scope,
            &raw mut index,
        );
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            Self::call(self_, self_, inner);
            inner = Scope::sibling(inner);
        }
    }
}

pub unsafe fn ensure_debug_script_scope_info(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
) -> Handle<DebugScriptScopeInfo> {
    let cached_info = Debug::get_script_scope_info(Isolate::debug(isolate), script);
    if !cached_info.is_null() {
        return handle::<Tagged<DebugScriptScopeInfo>, DebugScriptScopeInfo>(cached_info.deref(), isolate);
    }
    check!(is_string_heap_object(Script::source(script.arrow().arrow().arrow()).base), c"IsString(script->source())");
    // UnoptimizedCompileFlags::for_script_compile automatically initializes flags
    // from the script object:
    // - Sets is_toplevel(true) and preserves REPL and module flags.
    // - Restores outer_language_mode and compilation kind (host, eval, wrapped,
    //   Function constructor).
    // - For wrapped scripts, sets function_syntax_kind to Wrapped and is_eval.
    //
    // Eager compilation ensures all inner function scopes are parsed rather
    // than skipped. Marking as reparse prevents spawning background parallel
    // compile tasks and preserves context allocation flags.
    let mut flags = *UnoptimizedCompileFlags::set_is_eager(
        &mut UnoptimizedCompileFlags::for_script_compile(isolate, script.deref()),
        true,
    );
    UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
    let mut maybe_outer_scope = MaybeDirectHandle::<ScopeInfo>::new();
    if Script::has_eval_from_scope_info(script.arrow().arrow().arrow()) {
        maybe_outer_scope =
            MaybeDirectHandle::<ScopeInfo>::from_direct_handle(direct_handle_tagged::<Tagged<ScopeInfo>, ScopeInfo>(
                cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(Script::eval_from_scope_info(
                    script.arrow().arrow().arrow(),
                )),
                isolate,
            ));
    }
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    rt::object!(info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
    if !parse_program_scope_info(info, script, maybe_outer_scope, isolate, ReportStatisticsMode::new(false)) {
        return Handle::null();
    }
    let debug_info = serialize_debug_script_scope_info(isolate, FunctionLiteral::scope(ParseInfo::literal(info)));
    Debug::set_script_scope_info(
        Isolate::debug(isolate),
        script,
        DirectHandle::<DebugScriptScopeInfo>::from_handle(debug_info),
    );
    debug_info
}

pub unsafe fn debug_script_scope_count(info: Tagged<DebugScriptScopeInfo>) -> i32 { get_scope_count(info) }

pub unsafe fn find_closure_scope_i32(
    info: DirectHandle<DebugScriptScopeInfo>,
    start_position: i32,
    end_position: i32,
    scope_type: ScopeType,
) -> optional<DebugScriptScope> {
    // serialize_debug_script_scope_info() emits scopes in DFS pre-order, so scanning
    // the offset table linearly visits the scopes in the same order the AST
    // traversal did.
    let scope_count = debug_script_scope_count(info.deref());
    for i in 0..scope_count {
        let scope = DebugScriptScope::from_index(info, i);
        if DebugScriptScope::scope_type(&raw const scope) == scope_type
            && DebugScriptScope::start_position(&raw const scope) == start_position
            && DebugScriptScope::end_position(&raw const scope) == end_position
        {
            return optional::from_v(scope);
        }
    }
    optional::from_nullopt_t(NULLOPT)
}

pub unsafe fn find_closure_scope(
    info: DirectHandle<DebugScriptScopeInfo>,
    shared: Tagged<SharedFunctionInfo>,
) -> optional<DebugScriptScope> {
    let scope_type = ScopeInfo::scope_type(SharedFunctionInfo::scope_info(shared.arrow()).arrow());
    if !matches!(scope_type, ScopeType::FUNCTION_SCOPE) {
        return optional::from_v(DebugScriptScope::from_index(info, 0));
    }
    find_closure_scope_i32(
        info,
        SharedFunctionInfo::start_position(shared.arrow()),
        SharedFunctionInfo::end_position(shared.arrow()),
        scope_type,
    )
}

/// Visits all descendants of `scope` and narrows `*best` down to the scope with
/// the tightest bounds around `position`.
pub unsafe fn narrow_to_innermost_scope(scope: DebugScriptScope, position: i32, best: *mut DebugScriptScope) {
    let mut child = DebugScriptScope::first_child(&raw const scope);
    while __optional_storage_base::<DebugScriptScope, OptionalDestructBaseTrue<DebugScriptScope>>::has_value_2(
        &raw const child.base.base.base.base.base,
    ) {
        'next: {
            if DebugScriptScope::is_function_scope(optional::<DebugScriptScope>::arrow_mut(&raw mut child)) {
                break 'next;
            }
            // Update `*best` if `child` contains `position` and is a tighter fit than
            // the currently best scope. Generators have the same source position as
            // the scope they belong to, so we also check for equality.
            if DebugScriptScope::contains_position(
                optional::<DebugScriptScope>::arrow_mut(&raw mut child),
                position,
                /* is_closure_found= */ true,
            ) && DebugScriptScope::start_position(optional::<DebugScriptScope>::arrow_mut(&raw mut child))
                >= DebugScriptScope::start_position(best)
                && DebugScriptScope::end_position(optional::<DebugScriptScope>::arrow_mut(&raw mut child))
                    <= DebugScriptScope::end_position(best)
            {
                *best = *optional::<DebugScriptScope>::deref_mut_2(&raw mut child);
            }
            narrow_to_innermost_scope(*optional::<DebugScriptScope>::deref_mut_2(&raw mut child), position, best);
        }
        child = DebugScriptScope::next_sibling(optional::<DebugScriptScope>::arrow_mut(&raw mut child));
    }
}

pub unsafe fn find_innermost_scope(closure_scope: DebugScriptScope, position: i32) -> DebugScriptScope {
    let mut best = closure_scope;
    narrow_to_innermost_scope(closure_scope, position, &raw mut best);
    best
}

pub unsafe fn find_eval_outer_scope(isolate: *mut Isolate, script: DirectHandle<Script>) -> optional<DebugScriptScope> {
    if !matches!(Script::compilation_kind(script.arrow().arrow().arrow()), CompilationKind::DirectEval)
        || !Script::has_eval_from_shared(script.arrow().arrow().arrow())
    {
        return optional::from_nullopt_t(NULLOPT);
    }
    let outer_shared = DirectHandle::<SharedFunctionInfo>::with_object(
        Script::eval_from_shared(script.arrow().arrow().arrow()),
        isolate,
    );
    if !is_script_heap_object(SharedFunctionInfo::script(outer_shared.arrow().arrow().arrow())) {
        return optional::from_nullopt_t(NULLOPT);
    }
    let outer_script = DirectHandle::<Script>::with_object(
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            outer_shared.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let outer_info = ensure_debug_script_scope_info(isolate, outer_script);
    if outer_info.base.is_null() {
        return optional::from_nullopt_t(NULLOPT);
    }
    let mut closure_scope =
        find_closure_scope(DirectHandle::<DebugScriptScopeInfo>::from_handle(outer_info), outer_shared.deref());
    if !__optional_storage_base::<DebugScriptScope, OptionalDestructBaseTrue<DebugScriptScope>>::has_value_2(
        &raw const closure_scope.base.base.base.base.base,
    ) {
        return optional::from_nullopt_t(NULLOPT);
    }
    optional::from_v(find_innermost_scope(
        *optional::<DebugScriptScope>::deref_mut_2(&raw mut closure_scope),
        Script::get_eval_position(isolate, script),
    ))
}

pub unsafe fn is_debugger_visible_parent(child: *const DebugScriptScope, parent: *const DebugScriptScope) -> bool {
    if !DebugScriptScope::is_hidden(parent) {
        return true;
    }
    if DebugScriptScope::variable_count(parent) == 0 {
        return false;
    }
    let mut p: i32 = 0;
    while p < DebugScriptScope::variable_count(parent) {
        'next: {
            let parent_var = DebugScriptScope::variable(parent, p);
            if parent_var.is_synthetic {
                break 'next;
            }
            let mut redeclared = false;
            let mut c: i32 = 0;
            'outer: while c < DebugScriptScope::variable_count(child) {
                'next2: {
                    let child_var = DebugScriptScope::variable(child, c);
                    if child_var.is_synthetic {
                        break 'next2;
                    }
                    if child_var.name.base.base.eq(parent_var.name.base.base) {
                        redeclared = true;
                        break 'outer;
                    }
                }
                c += 1;
            }
            if !redeclared {
                return true;
            }
        }
        p += 1;
    }
    false
}
