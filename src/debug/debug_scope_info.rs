// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-info.cc, src/debug/debug-scope-info.h

use crate::lib::iterator::distance_2;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::unordered_map::{UnorderedMapI32Scope, eq};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_13,
    BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::logging::{check, check_eq, check_ge, check_lt, check_not_null, v8_fatal};
use crate::src::base::memory::{
    read_unaligned_value_str, read_unaligned_value_str_2, write_unaligned_value, write_unaligned_value_2,
};
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_isize, checked_cast_i32_usize, checked_cast_u32_usize};
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, INT32_SIZE, InitializationFlag, LanguageMode, ScopeType,
    UINT32_SIZE, VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast};
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{
    CastTraitsInternalizedString, HeapObject, is_internalized_string_heap_object, is_script_heap_object,
    is_string_heap_object,
};
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{CompilationKind, Script};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program_scope_info;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapI32, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetI32, ne};
use rt::{Place as _, Ptr, Text as _};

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
    // DCHECK_EQ(location, VariableLocation::MODULE);
    // DCHECK_NE(index, 0);
    pub unsafe fn is_export(&self) -> bool { self.index > 0 }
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
/// base::ReadUnalignedValue/base::WriteUnalignedValue, so the reduced alignment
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
    pub unsafe fn slot_index(&self) -> Ptr<i32> { Ptr::new(&raw const self.slot_index_bytes as *mut i32) }

    #[inline(always)]
    pub unsafe fn location_mode_flags(&self) -> Ptr<u16> {
        Ptr::new(&raw const self.location_mode_flags_bytes as *mut u16)
    }

    #[inline(always)]
    pub unsafe fn initializer_position(&self) -> Ptr<i32> {
        Ptr::new(&raw const self.initializer_position_bytes as *mut i32)
    }

    #[inline(always)]
    pub unsafe fn name_index(&self) -> Ptr<i32> { Ptr::new(&raw const self.name_index_bytes as *mut i32) }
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
    rt::dcheck!(index >= -1);
    // Deliberately a CHECK: silently truncating here would hand the debugger a
    // plausible-looking but wrong slot index.
    let _cmp = index <= MAX_ALLOC_INFO_INDEX;
    rt::check!(_cmp, v8_fatal, c"index <= kMaxAllocInfoIndex");
    (((index as u32) << ALLOC_INFO_INDEX_SHIFT) | info as u32) as i32
}

pub unsafe fn decode_alloc_info(val: i32) -> pair<VariableAllocationInfo, i32> {
    // C++20 guarantees an arithmetic (sign-extending) shift for signed types.
    pair::with_u1(VariableAllocationInfo::from_raw(val & 3), val >> ALLOC_INFO_INDEX_SHIFT)
}

pub unsafe fn get_scope_count(info: Tagged<DebugScriptScopeInfo>) -> i32 {
    let bytes = info.numeric_data();
    // DCHECK_GE(bytes->length().value(), INT32_SIZE);
    read_unaligned_value_str(bytes.begin())
}

pub unsafe fn get_scope_offset(info: Tagged<DebugScriptScopeInfo>, scope_index: i32) -> u32 {
    check_ge!(scope_index, 0, c"scope_index >= 0");
    check_lt!(scope_index, get_scope_count(info), c"scope_index < GetScopeCount(info)");
    let ptr =
        info.numeric_data().begin().offset(INT32_SIZE as isize).offset(scope_index.wrapping_mul(UINT32_SIZE) as isize);
    read_unaligned_value_str(ptr)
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
    pub unsafe fn write<T: Copy>(&self, value: T) {
        write_unaligned_value(self.cursor, value);
        self.m().cursor = self.cursor.wrapping_add(size_of::<T>());
    }

    #[inline]
    pub unsafe fn write_debug_variable_entry(&self, value: DebugVariableEntry) {
        write_unaligned_value_2(self.cursor, value);
        self.m().cursor = self.cursor.wrapping_add(size_of::<DebugVariableEntry>());
    }

    #[inline]
    pub unsafe fn write_scope_record(&self, value: Ptr<ScopeRecord>) {
        write_unaligned_value_2(self.cursor, *value);
        self.m().cursor = self.cursor.wrapping_add(size_of::<ScopeRecord>());
    }

    #[inline]
    pub unsafe fn cursor(self) -> usize { self.cursor }
}

impl DebugScriptScope {
    pub unsafe fn payload(&self) -> Ptr<u8> { self.info.numeric_data().begin().offset(self.offset as isize) }

    pub unsafe fn flags(&self) -> u32 { read_unaligned_value_str_2::<ScopeRecord>(self.payload()).flags }

    pub unsafe fn from_index(info: DirectHandle<DebugScriptScopeInfo>, scope_index: i32) -> Self {
        check_ge!(scope_index, 0, c"scope_index >= 0");
        check_lt!(scope_index, get_scope_count(info.deref()), c"scope_index < GetScopeCount(*info)");
        let offset = get_scope_offset(info.deref(), scope_index);
        Self::new(info, scope_index, offset)
    }

    /// Tree Navigation
    pub unsafe fn parent(&self) -> optional_3<Self> {
        let parent_idx = self.parent_index();
        if parent_idx == -1 {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(Self::from_index(self.info, parent_idx))
    }

    pub unsafe fn first_child(&self) -> optional_3<Self> {
        if !<BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(self.flags()) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(Self::from_index(self.info, self.scope_index.wrapping_add(1)))
    }

    pub unsafe fn next_sibling(&self) -> optional_3<Self> {
        if !<BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags()) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let sibling_ptr = self.payload().add(self.next_sibling_offset());
        let sibling_idx = read_unaligned_value_str::<i32>(sibling_ptr);
        optional_3::from_value(Self::from_index(self.info, sibling_idx))
    }

    pub unsafe fn start_position(&self) -> i32 {
        read_unaligned_value_str_2::<ScopeRecord>(self.payload()).start_position
    }

    pub unsafe fn end_position(&self) -> i32 { read_unaligned_value_str_2::<ScopeRecord>(self.payload()).end_position }

    /// Returns true if `position` lies within this scope.
    ///
    /// `is_closure_found` controls how strict we are about the end position:
    /// while the closure scope hasn't been determined yet we also accept
    /// `position == end_position()`, since nested arrow functions can share their
    /// end position with the function they are embedded in.
    pub unsafe fn contains_position(&self, position: i32, is_closure_found: bool) -> bool {
        // In case the closure scope hasn't been found yet, we are less strict about
        // recursing downwards. This might be the case for nested arrow functions
        // that have the same end position.
        let position_fits_end: bool =
            if is_closure_found { position < self.end_position() } else { position <= self.end_position() };
        // While we're evaluating a class, the calling function will have a class
        // context on the stack with a range that starts at Token::Class, and the
        // source position will also point to Token::Class. To identify the matching
        // scope we include start in the accepted range for class scopes.
        //
        // Similarly "with" scopes can already have bytecodes where the source
        // position points to the closing parenthesis with the "with" context
        // already pushed.
        let position_fits_start: bool = if self.is_class_scope() || self.is_with_scope() {
            self.start_position() <= position
        } else {
            self.start_position() < position
        };
        position_fits_start && position_fits_end
    }

    pub unsafe fn parent_index(&self) -> i32 {
        read_unaligned_value_str_2::<ScopeRecord>(self.payload()).parent_scope_index
    }

    pub unsafe fn scope_type(&self) -> ScopeType { <BitField<ScopeType, 0, 4>>::decode(self.flags()) }

    /// Scope Predicates
    pub unsafe fn is_script_scope(&self) -> bool {
        matches!(self.scope_type(), ScopeType::SCRIPT_SCOPE) || matches!(self.scope_type(), ScopeType::REPL_MODE_SCOPE)
    }

    pub unsafe fn is_function_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::FUNCTION_SCOPE) }

    pub unsafe fn is_block_scope(&self) -> bool {
        matches!(self.scope_type(), ScopeType::BLOCK_SCOPE) || matches!(self.scope_type(), ScopeType::CLASS_SCOPE)
    }

    pub unsafe fn is_declaration_scope(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn language_mode(&self) -> LanguageMode {
        <BitField<LanguageMode, 7, 1>>::decode::<{ <BitField<LanguageMode, 7, 1>>::MASK_LANGUAGE_MODE }>(self.flags())
    }

    pub unsafe fn is_arrow_scope(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn is_class_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::CLASS_SCOPE) }

    pub unsafe fn is_with_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::WITH_SCOPE) }

    pub unsafe fn is_module_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::MODULE_SCOPE) }

    pub unsafe fn is_eval_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::EVAL_SCOPE) }

    pub unsafe fn is_catch_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::CATCH_SCOPE) }

    pub unsafe fn is_repl_mode_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::REPL_MODE_SCOPE) }

    pub unsafe fn is_hidden(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn has_this_declaration(&self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn has_this_reference(&self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn has_simple_parameters(&self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn has_arguments(&self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn has_function_variable(&self) -> bool {
        <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn sloppy_eval_can_extend_vars(&self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(self.flags())
    }

    pub unsafe fn needs_context(&self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(self.flags())
    }

    /// Chained offset calculation methods (private to DebugScriptScope).
    pub unsafe fn next_sibling_offset(&self) -> usize { size_of::<ScopeRecord>() }

    pub unsafe fn context_id_offset(&self) -> usize {
        self.next_sibling_offset().wrapping_add(
            if <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags()) {
                INT32_SIZE
            } else {
                0i32
            } as usize,
        )
    }

    pub unsafe fn receiver_info_offset(&self) -> usize {
        self.context_id_offset().wrapping_add(
            if <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(self.flags()) {
                INT32_SIZE
            } else {
                0i32
            } as usize,
        )
    }

    pub unsafe fn arguments_info_offset(&self) -> usize {
        self.receiver_info_offset().wrapping_add(if <BitField<bool, 10, 1>>::decode::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
        >(self.flags())
        {
            INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn function_variable_offset(&self) -> usize {
        self.arguments_info_offset().wrapping_add(if <BitField<bool, 15, 1>>::decode::<
            { <BitField<bool, 15, 1>>::MASK_BOOL },
        >(self.flags())
        {
            INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn variables_offset(&self) -> usize {
        self.function_variable_offset().wrapping_add(if <BitField<bool, 16, 1>>::decode::<
            { <BitField<bool, 16, 1>>::MASK_BOOL },
        >(self.flags())
        {
            2 * INT32_SIZE
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn record_size(&self) -> usize {
        self.variables_offset()
            .wrapping_add((self.variable_count() as usize).wrapping_mul(size_of::<DebugVariableEntry>()))
    }

    /// Context Info, returns a valid ID only when needs_context() == true.
    pub unsafe fn unique_id_in_script(&self) -> i32 {
        if !self.needs_context() {
            return -3;
        }
        read_unaligned_value_str(self.payload().add(self.context_id_offset()))
    }

    /// Special Variables Info
    /// Returns a pair of {VariableAllocationInfo, index}. When allocated, the
    /// second element represents the stack slot index or context slot index of the
    /// receiver variable (or -1 if none/unallocated).
    pub unsafe fn receiver_info(&self) -> pair<VariableAllocationInfo, i32> {
        if !self.has_this_declaration() {
            return pair::with_u1(VariableAllocationInfo::NONE, -1);
        }
        decode_alloc_info(read_unaligned_value_str::<i32>(self.payload().add(self.receiver_info_offset())))
    }

    /// Returns a pair of {VariableAllocationInfo, index}. When allocated, the
    /// second element represents the stack slot index or context slot index of the
    /// arguments variable (or -1 if none/unallocated).
    pub unsafe fn arguments_info(&self) -> pair<VariableAllocationInfo, i32> {
        if !self.has_arguments() {
            return pair::with_u1(VariableAllocationInfo::NONE, -1);
        }
        decode_alloc_info(read_unaligned_value_str::<i32>(self.payload().add(self.arguments_info_offset())))
    }

    pub unsafe fn function_variable_payload(&self) -> Ptr<u8> {
        if !self.has_function_variable() {
            return Ptr::null();
        }
        self.payload().add(self.function_variable_offset())
    }

    pub unsafe fn function_variable_info(&self) -> pair<VariableAllocationInfo, i32> {
        let ptr = self.function_variable_payload();
        if ptr.is_null() {
            return pair::with_u1(VariableAllocationInfo::NONE, -1);
        }
        decode_alloc_info(read_unaligned_value_str::<i32>(ptr))
    }

    pub unsafe fn function_variable_name(&self) -> Tagged<InternalizedString> {
        let ptr = self.function_variable_payload();
        if ptr.is_null() {
            return Tagged::new();
        }
        let name_index = read_unaligned_value_str::<i32>(ptr.offset(INT32_SIZE as isize));
        check_ge!(name_index, 0, c"name_index >= 0");
        check_lt!(
            name_index as u32,
            *Ptr::to(&mut self.info.string_table().length()).value_move(),
            c"static_cast<uint32_t>(name_index) < info_->string_table()->length().value()"
        );
        checked_cast::<
            InternalizedString,
            Object,
            _,
            _,
            CastTraitsImpl<InternalizedString>,
            CastTraitsInternalizedString,
            (),
            _,
            CastTraitsInternalizedString,
            (),
            _,
            _,
            _,
            _,
        >(self.info.string_table().get(name_index as u32))
    }

    /// Local Variables Info
    pub unsafe fn variable_count(&self) -> i32 { read_unaligned_value_str_2::<ScopeRecord>(self.payload()).var_count }

    pub unsafe fn variables_payload(&self) -> Ptr<u8> { self.payload().add(self.variables_offset()) }

    pub unsafe fn variable(&self, index: i32) -> DebugVariableInfo {
        check_ge!(index, 0, c"index >= 0");
        check_lt!(index, self.variable_count(), c"index < variable_count()");
        let entry_ptr = self.variables_payload().add((index as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        let entry = read_unaligned_value_str_2::<DebugVariableEntry>(entry_ptr);
        check_ge!(entry.name_index().read_unaligned(), 0, c"entry.name_index >= 0");
        check_lt!(
            entry.name_index().read_unaligned() as u32,
            *Ptr::to(&mut self.info.string_table().length()).value_move(),
            c"static_cast<uint32_t>(entry.name_index) < info_->string_table()->length().value()"
        );
        let name = checked_cast::<
            InternalizedString,
            Object,
            _,
            Tagged<InternalizedString>,
            CastTraitsImpl<InternalizedString>,
            CastTraitsInternalizedString,
            (),
            _,
            CastTraitsInternalizedString,
            (),
            _,
            _,
            _,
            _,
        >(self.info.string_table().get(entry.name_index().read_unaligned() as u32));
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
    isolate: Ptr<Isolate>,
    script_scope: Ptr<DeclarationScope>,
) -> Handle_2<DebugScriptScopeInfo> {
    rt::dcheck!(!script_scope.is_null());
    // DCHECK(script_scope->is_toplevel_scope());
    let zone = script_scope.zone();
    let mut string_table = ZoneVector::<Ptr<AstRawString>>::new(zone);
    rt::object!(string_map = ZoneAbslFlatHashMapI32::construct(zone, 0));
    let get_or_insert_string = {
        let string_table = string_table.p();
        move |mut raw_name: Ptr<AstRawString>| -> i32 {
            check_not_null!(raw_name, c"(raw_name) != nullptr");
            let it = RawHashSetI32::find_mut::<Ptr<AstRawString>, map_slot_type<Ptr<AstRawString>, i32>, ()>(
                &*string_map,
                raw_name.p(),
            );
            if ne(it.p(), Ptr::to(&mut RawHashSetI32::end_mut::<map_slot_type<Ptr<AstRawString>, i32>>(&*string_map))) {
                return it.arrow().second;
            }
            let mut index = checked_cast_i32_usize(string_table.size());
            RawHashSetI32::emplace::<Ptr<i32>, ()>(&*string_map, raw_name.p(), index.p());
            string_table.push_back_copy(raw_name.p());
            index
        }
    };
    rt::scoped!(
        vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
        all_scopes = vector::<Ptr<Scope>, allocator<Ptr<Scope>>>::new()
    );
    rt::scoped!(UnorderedMapI32Scope, scope_to_index = UnorderedMapI32Scope::new());
    let mut collect =
        SerializeDebugScriptScopeInfoClosure { all_scopes: all_scopes.p(), scope_to_index: scope_to_index.p() };
    collect.call(collect.p(), script_scope.cast());
    // DCHECK(!all_scopes.empty());
    // DCHECK(!all_scopes[0]->is_with_scope());
    let scope_to_index = scope_to_index.p();
    let find_scope_index = move |s: Ptr<Scope>| -> i32 {
        if s.is_null() {
            return -1;
        }
        let it = scope_to_index.find_mut_2(s.p());
        if !eq(it, scope_to_index.end_mut()) { it.second } else { -1 }
    };
    // DCHECK_EQ(find_scope_index(all_scopes[0]->outer_scope()), -1);
    // Stage 1: Pre-calculate exact required byte size and scope offsets.
    let mut total_size = (INT32_SIZE as usize).wrapping_add(all_scopes.size().wrapping_mul(UINT32_SIZE as usize));
    rt::scoped!(vector<u32, allocator<u32>>, offsets = vector::<u32, allocator<u32>>::new());
    offsets.reserve(all_scopes.size());
    let mut i: usize = 0;
    while i < all_scopes.size() {
        offsets.push_back_move(checked_cast_u32_usize(total_size));
        total_size = total_size.wrapping_add(size_of::<ScopeRecord>());
        if find_scope_index((*all_scopes.index_mut(i)).sibling()) != -1 {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if (*all_scopes.index_mut(i)).needs_context() {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if (*all_scopes.index_mut(i)).is_declaration_scope()
            && (*all_scopes.index_mut(i)).as_declaration_scope_mut().has_this_declaration()
        {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if (*all_scopes.index_mut(i)).is_declaration_scope()
            && !(*all_scopes.index_mut(i)).as_declaration_scope_mut().arguments().is_null()
        {
            total_size = total_size.wrapping_add(INT32_SIZE as usize);
        }
        if (*all_scopes.index_mut(i)).is_declaration_scope()
            && !(*all_scopes.index_mut(i)).as_declaration_scope_mut().function_var().is_null()
        {
            total_size = total_size.wrapping_add((2 * INT32_SIZE) as usize);
        }
        let var_count = checked_cast_i32_isize(distance_2(
            (*all_scopes.index_mut(i)).locals().begin_mut(),
            (*all_scopes.index_mut(i)).locals().end_mut(),
        ));
        total_size = total_size.wrapping_add((var_count as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        i += 1;
    }
    // Stage 2: Allocate a ByteArray and write directly into it with
    // ByteArrayWriter.
    let byte_array = isolate.factory().new_byte_array(
        checked_cast_u32_usize(total_size),
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    let header_writer = ByteArrayWriter::new(byte_array.begin().raw() as usize);
    header_writer.write(checked_cast_i32_usize(all_scopes.size()));
    let mut i: usize = 0;
    while i < all_scopes.size() {
        header_writer.write(*offsets.index_mut(i));
        i += 1;
    }
    let mut i: usize = 0;
    while i < all_scopes.size() {
        let record = (byte_array.begin().raw() as usize).wrapping_add(*offsets.index_mut(i) as usize);
        let scope = *all_scopes.index_mut(i);
        let next_sibling: i32 = find_scope_index(scope.sibling());
        let has_sibling = next_sibling != -1;
        let needs_context = scope.needs_context();
        let mut has_this_decl = false;
        let mut has_arguments = false;
        let mut has_function_var = false;
        let mut flags: u32 = 0;
        flags = <BitField<ScopeType, 0, 4>>::update::<{ <BitField<ScopeType, 0, 4>>::MASK_SCOPE_TYPE }, 0, 0>(
            flags,
            scope.scope_type(),
        );
        flags = <BitField<bool, 4, 1>>::update::<{ <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }>(
            flags,
            !scope.inner_scope().is_null(),
        );
        flags = <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }>(
            flags,
            has_sibling,
        );
        flags = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }>(
            flags,
            scope.is_hidden(),
        );
        flags = <BitField<LanguageMode, 7, 1>>::update::<
            { <BitField<LanguageMode, 7, 1>>::MASK_LANGUAGE_MODE },
            0,
            { BIT_FIELD_SHIFT_7 },
        >(flags, scope.language_mode());
        flags = <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_8 }>(
            flags,
            scope.is_declaration_scope(),
        );
        flags = <BitField<bool, 11, 1>>::update::<{ <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }>(
            flags,
            scope.has_this_reference(),
        );
        flags = <BitField<bool, 14, 1>>::update::<{ <BitField<bool, 14, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_14 }>(
            flags,
            needs_context,
        );
        if scope.is_declaration_scope() {
            let decl_scope = scope.as_declaration_scope_mut();
            has_this_decl = decl_scope.has_this_declaration();
            has_arguments = !decl_scope.arguments().is_null();
            has_function_var = !decl_scope.function_var().is_null();
            flags = <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }>(
                flags,
                decl_scope.is_arrow_scope(),
            );
            flags = <BitField<bool, 10, 1>>::update::<{ <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }>(
                flags,
                has_this_decl,
            );
            flags = <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                flags,
                decl_scope.has_simple_parameters(),
            );
            flags = <BitField<bool, 13, 1>>::update::<{ <BitField<bool, 13, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_13 }>(
                flags,
                decl_scope.sloppy_eval_can_extend_vars(),
            );
        }
        flags = <BitField<bool, 15, 1>>::update::<{ <BitField<bool, 15, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_15 }>(
            flags,
            has_arguments,
        );
        flags = <BitField<bool, 16, 1>>::update::<{ <BitField<bool, 16, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_16 }>(
            flags,
            has_function_var,
        );
        let var_count = checked_cast_i32_isize(distance_2(scope.locals().begin_mut(), scope.locals().end_mut()));
        let parent_scope_index: i32 = find_scope_index(scope.outer_scope());
        rt::dcheck!((parent_scope_index == -1) == (i == 0));
        let writer = ByteArrayWriter::new(record);
        writer.write_scope_record(Ptr::to(&mut ScopeRecord {
            start_position: scope.start_position(),
            end_position: scope.end_position(),
            parent_scope_index,
            flags,
            var_count,
        }));
        if has_sibling {
            writer.write(next_sibling);
        }
        if needs_context {
            // We only need the context ID to match DebugScopeInfo against runtime
            // ScopeInfo. V8 omits runtime ScopeInfo for any scope that doesn't need a
            // context so we don't need to waste the bytes.
            writer.write(scope.unique_id_in_script());
        }
        if has_this_decl {
            let var = scope.as_declaration_scope_mut().receiver();
            rt::dcheck!(!matches!(var.location(), VariableLocation::LOOKUP));
            let info: VariableAllocationInfo = if matches!(var.location(), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            writer.write(encode_alloc_info(info, var.index()));
        }
        if has_arguments {
            let var = scope.as_declaration_scope_mut().arguments();
            rt::dcheck!(!matches!(var.location(), VariableLocation::LOOKUP));
            let info: VariableAllocationInfo = if matches!(var.location(), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            writer.write(encode_alloc_info(info, var.index()));
        }
        if has_function_var {
            let var = scope.as_declaration_scope_mut().function_var();
            rt::dcheck!(!matches!(var.location(), VariableLocation::LOOKUP));
            let info: VariableAllocationInfo = if matches!(var.location(), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            writer.write(encode_alloc_info(info, var.index()));
            let name_index: i32 = get_or_insert_string(var.raw_name());
            writer.write(name_index);
        }
        let range = scope.locals();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let var = *begin.deref();
            rt::dcheck!(var.scope() == scope);
            // Variables declared in locals() must be statically allocated (or
            // unallocated if unused). They must never require dynamic lookup against
            // an outer context (e.g. VariableLocation::LOOKUP), which would indicate
            // dependence on outer runtime scopes such as WithScopes.
            rt::dcheck!(!matches!(var.location(), VariableLocation::LOOKUP));
            let raw = var.raw_name();
            // LINT.IfChange(variable_is_synthetic)
            // Keep in sync with ScopeInfo::variable_is_synthetic() in
            // src/objects/scope-info.cc.
            let is_synthetic = !raw.is_null()
                && (raw.is_empty()
                    || raw.first_character() == b'.' as u16
                    || raw.is_private_name()
                    || raw.is_one_byte_equal_to(c"this".p()));
            // LINT.ThenChange(/src/objects/scope-info.cc:variable_is_synthetic)
            // LINT.IfChange(VariableIsReceiver)
            // Keep in sync with Variable::is_receiver() in src/ast/variables.h.
            // Variable::is_receiver() asserts is_parameter() in debug builds.
            let is_receiver = var.is_parameter() && var.is_receiver();
            // LINT.ThenChange(/src/ast/variables.h:VariableIsReceiver)
            let is_hole_initialization_elided =
                matches!(var.initialization_flag(), InitializationFlag::NeedsInitialization)
                    && !var.binding_needs_init();
            let mut var_flags: u16 = 0;
            var_flags = BitField::<VariableLocation, 0, 4, u16>::update::<
                { BitField::<VariableLocation, 0, 4, u16>::MASK_VARIABLE_LOCATION },
                { BIT_FIELD_SHIFT_0 },
            >(var_flags, var.location());
            var_flags = BitField::<VariableMode, 4, 4, u16>::update::<
                { BitField::<VariableMode, 4, 4, u16>::MASK_VARIABLE_MODE },
                { BIT_FIELD_SHIFT_4 },
            >(var_flags, var.mode());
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
            writer.write_debug_variable_entry({
                let v = rt::room!(DebugVariableEntry);
                *v.slot_index().m() = var.index();
                *v.location_mode_flags().m() = var_flags;
                *v.initializer_position().m() = var.initializer_position();
                *v.name_index().m() = get_or_insert_string(var.raw_name());
                v
            });
            begin.inc();
        }
        let expected_size: usize =
            (if i + 1 < all_scopes.size() { *offsets.index_mut(i + 1) as usize } else { total_size })
                .wrapping_sub(*offsets.index_mut(i) as usize);
        check_eq!(writer.cursor(), record.wrapping_add(expected_size), c"writer.cursor() == record + expected_size");
        i += 1;
    }
    let final_string_table: DirectHandle<FixedArray> = if string_table.empty() {
        <DirectHandle<FixedArray>>::from_handle(isolate.factory().empty_fixed_array())
    } else {
        let string_count = checked_cast_u32_usize(string_table.size());
        let table = isolate.factory().new_fixed_array(string_count, AllocationType::Old, AllocationHint::new());
        for i in 0..string_count {
            let str_ = <DirectHandle<InternalizedString>>::from_handle((*string_table.index_mut(i as usize)).string());
            check!(is_internalized_string_heap_object(str_.deref().base), c"IsInternalizedString(*str)");
            table.set_value(i, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        }
        <DirectHandle<FixedArray>>::from_handle(table)
    };
    isolate.factory().new_debug_script_scope_info(DirectHandle::from_handle(byte_array), final_string_table)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfoClosure {
    pub all_scopes: Ptr<vector<Ptr<Scope>, allocator<Ptr<Scope>>>>,
    pub scope_to_index: Ptr<UnorderedMapI32Scope>,
}

impl SerializeDebugScriptScopeInfoClosure {
    #[inline]
    pub unsafe fn call(&self, self_: Ptr<Self>, mut scope: Ptr<Scope>) {
        let mut index = checked_cast_i32_usize(self.all_scopes.size());
        self.all_scopes.push_back_copy(scope);
        self.scope_to_index.emplace::<Ptr<Ptr<Scope>>, Ptr<i32>, i32>(scope.p(), index.p());
        let mut inner = scope.inner_scope();
        while !inner.is_null() {
            self_.call(self_, inner);
            inner = inner.sibling();
        }
    }
}

pub unsafe fn ensure_debug_script_scope_info(
    isolate: Ptr<Isolate>,
    script: DirectHandle<Script>,
) -> Handle_2<DebugScriptScopeInfo> {
    let cached_info = isolate.debug().get_script_scope_info(script);
    if !cached_info.is_null() {
        return handle(cached_info.deref(), isolate);
    }
    check!(is_string_heap_object(script.source().base), c"IsString(script->source())");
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
    let flags = *Ptr::to(&mut UnoptimizedCompileFlags::for_script_compile(isolate, script.deref())).set_is_eager(true);
    flags.set_is_reparse(true);
    let mut maybe_outer_scope = MaybeDirectHandle::<ScopeInfo>::new();
    if script.has_eval_from_scope_info() {
        maybe_outer_scope =
            MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(
                cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(script.eval_from_scope_info()),
                isolate,
            ));
    }
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    rt::object!(info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
    if !parse_program_scope_info(info, script, maybe_outer_scope, isolate, ReportStatisticsMode::new(false)) {
        return Handle_2::null();
    }
    let debug_info = serialize_debug_script_scope_info(isolate, info.literal().scope());
    isolate.debug().set_script_scope_info(script, DirectHandle::from_handle(debug_info));
    debug_info
}

pub unsafe fn debug_script_scope_count(info: Tagged<DebugScriptScopeInfo>) -> i32 { get_scope_count(info) }

pub unsafe fn find_closure_scope_i32(
    info: DirectHandle<DebugScriptScopeInfo>,
    start_position: i32,
    end_position: i32,
    scope_type: ScopeType,
) -> optional_3<DebugScriptScope> {
    // serialize_debug_script_scope_info() emits scopes in DFS pre-order, so scanning
    // the offset table linearly visits the scopes in the same order the AST
    // traversal did.
    let scope_count = debug_script_scope_count(info.deref());
    for i in 0..scope_count {
        let scope = DebugScriptScope::from_index(info, i);
        if scope.scope_type() == scope_type
            && scope.start_position() == start_position
            && scope.end_position() == end_position
        {
            return optional_3::from_value(scope);
        }
    }
    optional_3::from_nullopt_t(NULLOPT)
}

pub unsafe fn find_closure_scope(
    info: DirectHandle<DebugScriptScopeInfo>,
    shared: Tagged<SharedFunctionInfo>,
) -> optional_3<DebugScriptScope> {
    let scope_type = shared.scope_info().scope_type();
    if !matches!(scope_type, ScopeType::FUNCTION_SCOPE) {
        return optional_3::from_value(DebugScriptScope::from_index(info, 0));
    }
    find_closure_scope_i32(info, shared.start_position(), shared.end_position(), scope_type)
}

/// Visits all descendants of `scope` and narrows `*best` down to the scope with
/// the tightest bounds around `position`.
pub unsafe fn narrow_to_innermost_scope(scope: DebugScriptScope, position: i32, best: Ptr<DebugScriptScope>) {
    let mut child = scope.first_child();
    while child.base.has_value_2() {
        'next: {
            if child.arrow_mut_2().is_function_scope() {
                break 'next;
            }
            // Update `*best` if `child` contains `position` and is a tighter fit than
            // the currently best scope. Generators have the same source position as
            // the scope they belong to, so we also check for equality.
            if child.arrow_mut_2().contains_position(position, /* is_closure_found= */ true)
                && child.arrow_mut_2().start_position() >= best.start_position()
                && child.arrow_mut_2().end_position() <= best.end_position()
            {
                *best.m() = *child.deref_mut();
            }
            narrow_to_innermost_scope(*child.deref_mut(), position, best);
        }
        child = child.arrow_mut_2().next_sibling();
    }
}

pub unsafe fn find_innermost_scope(closure_scope: DebugScriptScope, position: i32) -> DebugScriptScope {
    let mut best = closure_scope;
    narrow_to_innermost_scope(closure_scope, position, best.p());
    best
}

pub unsafe fn find_eval_outer_scope(
    isolate: Ptr<Isolate>,
    script: DirectHandle<Script>,
) -> optional_3<DebugScriptScope> {
    if !matches!(script.compilation_kind(), CompilationKind::DirectEval) || !script.has_eval_from_shared() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let outer_shared = <DirectHandle<SharedFunctionInfo>>::with_object(script.eval_from_shared(), isolate);
    if !is_script_heap_object(outer_shared.script()) {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let outer_script = <DirectHandle<Script>>::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(outer_shared.script()),
        isolate,
    );
    let outer_info = ensure_debug_script_scope_info(isolate, outer_script);
    if outer_info.base.is_null() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let closure_scope = find_closure_scope(DirectHandle::from_handle(outer_info), outer_shared.deref());
    if !closure_scope.base.has_value_2() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    optional_3::from_value(find_innermost_scope(*closure_scope.deref_mut(), Script::get_eval_position(isolate, script)))
}

pub unsafe fn is_debugger_visible_parent(child: Ptr<DebugScriptScope>, parent: Ptr<DebugScriptScope>) -> bool {
    if !parent.is_hidden() {
        return true;
    }
    if parent.variable_count() == 0 {
        return false;
    }
    let mut p: i32 = 0;
    while p < parent.variable_count() {
        'next: {
            let parent_var = parent.variable(p);
            if parent_var.is_synthetic {
                break 'next;
            }
            let mut redeclared = false;
            let mut c: i32 = 0;
            'outer: while c < child.variable_count() {
                'next2: {
                    let child_var = child.variable(c);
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
