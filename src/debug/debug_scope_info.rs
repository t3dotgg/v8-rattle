// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-info.cc, src/debug/debug-scope-info.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_DebugScriptScope};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_Scope_ptr_7c8f0, vector_BigO};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_Scope_ptr_i32};
use crate::opaque::{HeapObjectSizeTag, ReportStatisticsModeTag};
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_CodeKind_0_4, BitField_VariableLocation_0_4_u16, BitField_VariableMode_4_4_u16, BitField_bool_10_1,
    BitField_bool_10_1_u16, BitField_bool_11_1, BitField_bool_12_1, BitField_bool_13_1, BitField_bool_14_1,
    BitField_bool_15_1, BitField_bool_16_1, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1,
    BitField_bool_8_1, BitField_bool_8_1_u16, BitField_bool_9_1, BitField_bool_9_1_u16, base_kShift_0b8df,
    base_kShift_148a0, base_kShift_185f4, base_kShift_1b599, base_kShift_20d63, base_kShift_21828, base_kShift_2d3a5,
    base_kShift_46c08, base_kShift_59609, base_kShift_6949d, base_kShift_aba77, base_kShift_af837, base_kShift_c9e3a,
    base_kShift_f0bc7,
};
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::memory::{
    base_ReadUnalignedValue_u8_ptr_48_daa27, base_ReadUnalignedValue_u8_ptr_48_e18b9,
    base_WriteUnalignedValue_usize_T_53_78337, base_WriteUnalignedValue_usize_T_53_e5471,
};
use crate::src::base::numerics::safe_conversions::{
    checked_cast_i32_CheckOnFailure_isize, checked_cast_i32_CheckOnFailure_usize, checked_cast_u32_CheckOnFailure_usize,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::{ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_};
use crate::src::common::globals::{
    AllocationHint, BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, CONTEXT, EVAL_SCOPE, FUNCTION_SCOPE, LanguageMode,
    MODULE_SCOPE, REPL_MODE_SCOPE, SCRIPT_SCOPE, ScopeType, VariableAllocationInfo, VariableLocation, VariableMode,
    WITH_SCOPE, allocation_type, kInt32Size, kNeedsInitialization, kTaggedAligned, kUInt32Size,
    variable_allocation_info,
};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__iterator::distance::__Cr_distance_Iterator__Iterator__Iterator__73_ad7c5;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    CheckedCast_InternalizedString_Object_Tagged, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::heap_object::{
    IsInternalizedString_Tagged_HeapObject, IsScript_Tagged_HeapObject, IsString_Tagged_HeapObject,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, script_compilation_kind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseProgram_MaybeDirectHandle_ScopeInfo;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMap_1a57, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_6822, raw_hash_set_6822_iterator,
};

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
// |  +12: uint32_t flags (ScopeType, IsHidden, NeedsContext, HasSibling, etc)|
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
    pub unsafe fn slot_index(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn location_mode_flags(&self) -> *mut u16 { (&raw const *self as *mut u8).add(4) as *mut u16 }

    #[inline(always)]
    pub unsafe fn initializer_position(&self) -> *mut i32 { (&raw const *self as *mut u8).add(6) as *mut i32 }

    #[inline(always)]
    pub unsafe fn name_index(&self) -> *mut i32 { (&raw const *self as *mut u8).add(10) as *mut i32 }
}

/// Encodes receiver, arguments, or function variable allocation info into a
/// 32-bit word:
/// - Bits 0..1: VariableAllocationInfo (NONE, STACK, CONTEXT, UNUSED)
/// - Bits 2..31: 30-bit signed slot/parameter index
///
/// In V8, stack-allocated receiver variables have parameter index -1 (allocated
/// via DeclarationScope::AllocateReceiver). Therefore, the index field is
/// treated as a signed two's-complement integer, requiring sign-extension upon
/// decoding.
///
/// A 16-bit word is not enough: context slot indices are only bounded by the
/// number of variables in the scope, and DeclarationScope::AllocateLocals()
/// deliberately allocates the function variable last, giving it the highest
/// index in its scope.
pub const kAllocInfoIndexShift: i32 = 2;

pub const kMaxAllocInfoIndex: i32 = (1 << 29) - 1;

pub unsafe fn EncodeAllocInfo(info: VariableAllocationInfo, index: i32) -> i32 {
    // Deliberately a CHECK: silently truncating here would hand the debugger a
    // plausible-looking but wrong slot index.
    let _cmp = CmpLEImpl_i32_i32(index, kMaxAllocInfoIndex);
    rt::check!(_cmp, V8_Fatal, c"index <= kMaxAllocInfoIndex");
    (index as u32).wrapping_shl(kAllocInfoIndexShift as u32) as i32 | info
}

pub unsafe fn DecodeAllocInfo(val: i32) -> pair<i32, i32> {
    // C++20 guarantees an arithmetic (sign-extending) shift for signed types.
    pair::<i32, i32>::__Cr_new_T_T_155_a811d(val & 3, val.wrapping_shr(kAllocInfoIndexShift as u32))
}

pub unsafe fn GetScopeCount(info: internal_Tagged_c3d49<DebugScriptScopeInfo, Tagged_HeapObject>) -> i32 {
    let bytes = DebugScriptScopeInfo::numeric_data(info.op_arrow());
    base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
        bytes.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
    ))
}

pub unsafe fn GetScopeOffset(
    info: internal_Tagged_c3d49<DebugScriptScopeInfo, Tagged_HeapObject>,
    scope_index: i32,
) -> u32 {
    let _cmp = CmpGEImpl_i32_i32(scope_index, 0);
    rt::check!(_cmp, V8_Fatal, c"scope_index >= 0");
    let _cmp = CmpLTImpl_i32_i32(scope_index, GetScopeCount(info));
    rt::check!(_cmp, V8_Fatal, c"scope_index < GetScopeCount(info)");
    let ptr = PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
        DebugScriptScopeInfo::numeric_data(info.op_arrow()).op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
    )
    .offset(kInt32Size as isize)
    .offset(scope_index.wrapping_mul(kUInt32Size) as isize) as *const u8;
    base_ReadUnalignedValue_u8_ptr_48_e18b9::<u32>(ptr)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArrayWriter {
    pub cursor_: usize,
}

impl ByteArrayWriter {
    #[inline]
    pub unsafe fn new(cursor: usize) -> Self { Self { cursor_: cursor } }

    #[inline]
    pub unsafe fn Write<T: Copy>(this: *mut Self, value: T) {
        base_WriteUnalignedValue_usize_T_53_e5471::<T>((*this).cursor_, value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<T>());
    }

    #[inline]
    pub unsafe fn Write_DebugVariableEntry(this: *mut Self, value: DebugVariableEntry) {
        base_WriteUnalignedValue_usize_T_53_78337::<DebugVariableEntry>((*this).cursor_, value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<DebugVariableEntry>());
    }

    #[inline]
    pub unsafe fn Write_ScopeRecord(this: *mut Self, value: *const ScopeRecord) {
        base_WriteUnalignedValue_usize_T_53_78337::<ScopeRecord>((*this).cursor_, *value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<ScopeRecord>());
    }

    #[inline]
    pub unsafe fn cursor(self) -> usize { self.cursor_ }
}

impl DebugScriptScope {
    pub unsafe fn payload(this: *const Self) -> *const u8 {
        PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
            DebugScriptScopeInfo::numeric_data((*this).info_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
        )
        .offset((*this).offset_ as isize)
    }

    pub unsafe fn flags(this: *const Self) -> u32 {
        base_ReadUnalignedValue_u8_ptr_48_daa27::<ScopeRecord>(Self::payload(this)).flags
    }

    pub unsafe fn FromIndex(info: DirectHandle<DebugScriptScopeInfo>, scope_index: i32) -> Self {
        let _cmp = CmpGEImpl_i32_i32(scope_index, 0);
        rt::check!(_cmp, V8_Fatal, c"scope_index >= 0");
        let _cmp = CmpLTImpl_i32_i32(scope_index, GetScopeCount(info.internal_op_deref_const_6bcd5()));
        rt::check!(_cmp, V8_Fatal, c"scope_index < GetScopeCount(*info)");
        let offset = GetScopeOffset(info.internal_op_deref_const_6bcd5(), scope_index);
        Self::new(info, scope_index, offset)
    }

    /// Tree Navigation
    pub unsafe fn parent(this: *const Self) -> __Cr_optional_15d95<Self> {
        let parent_idx = Self::parent_index(this);
        if parent_idx == -1 {
            return __Cr_optional_15d95::<Self>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<Self>::__Cr_new_T_389_124fd(Self::FromIndex((*this).info_, parent_idx))
    }

    pub unsafe fn first_child(this: *const Self) -> __Cr_optional_15d95<Self> {
        if !BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(Self::flags(this)) {
            return __Cr_optional_15d95::<Self>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<Self>::__Cr_new_T_389_124fd(Self::FromIndex(
            (*this).info_,
            (*this).scope_index_.wrapping_add(1),
        ))
    }

    pub unsafe fn next_sibling(this: *const Self) -> __Cr_optional_15d95<Self> {
        if !BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>(Self::flags(this)) {
            return __Cr_optional_15d95::<Self>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let sibling_ptr = Self::payload(this).add(Self::next_sibling_offset(this));
        let sibling_idx = base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(sibling_ptr);
        __Cr_optional_15d95::<Self>::__Cr_new_T_389_124fd(Self::FromIndex((*this).info_, sibling_idx))
    }

    pub unsafe fn start_position(this: *const Self) -> i32 {
        base_ReadUnalignedValue_u8_ptr_48_daa27::<ScopeRecord>(Self::payload(this)).start_position
    }

    pub unsafe fn end_position(this: *const Self) -> i32 {
        base_ReadUnalignedValue_u8_ptr_48_daa27::<ScopeRecord>(Self::payload(this)).end_position
    }

    /// Returns true if `position` lies within this scope.
    ///
    /// `is_closure_found` controls how strict we are about the end position:
    /// while the closure scope hasn't been determined yet we also accept
    /// `position == end_position()`, since nested arrow functions can share their
    /// end position with the function they are embedded in.
    pub unsafe fn ContainsPosition(this: *const Self, position: i32, is_closure_found: bool) -> bool {
        // In case the closure scope hasn't been found yet, we are less strict about
        // recursing downwards. This might be the case for nested arrow functions
        // that have the same end position.
        let position_fits_end: bool =
            if is_closure_found { position < Self::end_position(this) } else { position <= Self::end_position(this) };
        // While we're evaluating a class, the calling function will have a class
        // context on the stack with a range that starts at Token::kClass, and the
        // source position will also point to Token::kClass. To identify the matching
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
        base_ReadUnalignedValue_u8_ptr_48_daa27::<ScopeRecord>(Self::payload(this)).parent_scope_index
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType {
        BitField_CodeKind_0_4::base_decode_u32_b9b77::<{ BitField_CodeKind_0_4::base_kMask_d6734 }, { base_kShift_185f4 }>(
            Self::flags(this),
        )
    }

    /// Scope Predicates
    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        Self::scope_type(this) == SCRIPT_SCOPE || Self::scope_type(this) == REPL_MODE_SCOPE
    }

    pub unsafe fn is_function_scope(this: *const Self) -> bool { Self::scope_type(this) == FUNCTION_SCOPE }

    pub unsafe fn is_block_scope(this: *const Self) -> bool {
        Self::scope_type(this) == BLOCK_SCOPE || Self::scope_type(this) == CLASS_SCOPE
    }

    pub unsafe fn is_declaration_scope(this: *const Self) -> bool {
        BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>(Self::flags(this))
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_2d0da }>(Self::flags(this))
    }

    pub unsafe fn is_arrow_scope(this: *const Self) -> bool {
        BitField_bool_9_1::base_decode_u32_37bc9::<{ BitField_bool_9_1::base_kMask_fa0a0 }>(Self::flags(this))
    }

    pub unsafe fn is_class_scope(this: *const Self) -> bool { Self::scope_type(this) == CLASS_SCOPE }

    pub unsafe fn is_with_scope(this: *const Self) -> bool { Self::scope_type(this) == WITH_SCOPE }

    pub unsafe fn is_module_scope(this: *const Self) -> bool { Self::scope_type(this) == MODULE_SCOPE }

    pub unsafe fn is_eval_scope(this: *const Self) -> bool { Self::scope_type(this) == EVAL_SCOPE }

    pub unsafe fn is_catch_scope(this: *const Self) -> bool { Self::scope_type(this) == CATCH_SCOPE }

    pub unsafe fn is_repl_mode_scope(this: *const Self) -> bool { Self::scope_type(this) == REPL_MODE_SCOPE }

    pub unsafe fn is_hidden(this: *const Self) -> bool {
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(Self::flags(this))
    }

    pub unsafe fn has_this_declaration(this: *const Self) -> bool {
        BitField_bool_10_1::base_decode_u32_37bc9::<{ BitField_bool_10_1::base_kMask_687a2 }>(Self::flags(this))
    }

    pub unsafe fn has_this_reference(this: *const Self) -> bool {
        BitField_bool_11_1::base_decode_u32_37bc9::<{ BitField_bool_11_1::base_kMask_6d536 }>(Self::flags(this))
    }

    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        BitField_bool_12_1::base_decode_u32_37bc9::<{ BitField_bool_12_1::base_kMask_30aef }>(Self::flags(this))
    }

    pub unsafe fn has_arguments(this: *const Self) -> bool {
        BitField_bool_15_1::base_decode_u32_37bc9::<{ BitField_bool_15_1::base_kMask_bceab }>(Self::flags(this))
    }

    pub unsafe fn has_function_variable(this: *const Self) -> bool {
        BitField_bool_16_1::base_decode_u32_37bc9::<{ BitField_bool_16_1::base_kMask_9e95b }>(Self::flags(this))
    }

    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        BitField_bool_13_1::base_decode_u32_37bc9::<{ BitField_bool_13_1::base_kMask_b12a8 }>(Self::flags(this))
    }

    pub unsafe fn needs_context(this: *const Self) -> bool {
        BitField_bool_14_1::base_decode_u32_37bc9::<{ BitField_bool_14_1::base_kMask_c30cd }>(Self::flags(this))
    }

    /// Chained offset calculation methods (private to DebugScriptScope).
    pub unsafe fn next_sibling_offset(this: *const Self) -> usize { size_of::<ScopeRecord>() }

    pub unsafe fn context_id_offset(this: *const Self) -> usize {
        Self::next_sibling_offset(this).wrapping_add(if BitField_bool_5_1::base_decode_u32_37bc9::<
            { BitField_bool_5_1::base_kMask_1b288 },
        >(Self::flags(this))
        {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn receiver_info_offset(this: *const Self) -> usize {
        Self::context_id_offset(this).wrapping_add(if BitField_bool_14_1::base_decode_u32_37bc9::<
            { BitField_bool_14_1::base_kMask_c30cd },
        >(Self::flags(this))
        {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn arguments_info_offset(this: *const Self) -> usize {
        Self::receiver_info_offset(this).wrapping_add(if BitField_bool_10_1::base_decode_u32_37bc9::<
            { BitField_bool_10_1::base_kMask_687a2 },
        >(Self::flags(this))
        {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn function_variable_offset(this: *const Self) -> usize {
        Self::arguments_info_offset(this).wrapping_add(if BitField_bool_15_1::base_decode_u32_37bc9::<
            { BitField_bool_15_1::base_kMask_bceab },
        >(Self::flags(this))
        {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn variables_offset(this: *const Self) -> usize {
        Self::function_variable_offset(this).wrapping_add(if BitField_bool_16_1::base_decode_u32_37bc9::<
            { BitField_bool_16_1::base_kMask_9e95b },
        >(Self::flags(this))
        {
            2 * kInt32Size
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
        base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(Self::payload(this).add(Self::context_id_offset(this)))
    }

    /// Special Variables Info
    /// Returns a pair of {VariableAllocationInfo, index}. When allocated, the
    /// second element represents the stack slot index or context slot index of the
    /// receiver variable (or -1 if none/unallocated).
    pub unsafe fn receiver_info(this: *const Self) -> pair<i32, i32> {
        if !Self::has_this_declaration(this) {
            return pair::<i32, i32>::__Cr_new_T_T_155_a811d(variable_allocation_info::NONE, -1);
        }
        DecodeAllocInfo(base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(
            Self::payload(this).add(Self::receiver_info_offset(this)),
        ))
    }

    /// Returns a pair of {VariableAllocationInfo, index}. When allocated, the
    /// second element represents the stack slot index or context slot index of the
    /// arguments variable (or -1 if none/unallocated).
    pub unsafe fn arguments_info(this: *const Self) -> pair<i32, i32> {
        if !Self::has_arguments(this) {
            return pair::<i32, i32>::__Cr_new_T_T_155_a811d(variable_allocation_info::NONE, -1);
        }
        DecodeAllocInfo(base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(
            Self::payload(this).add(Self::arguments_info_offset(this)),
        ))
    }

    pub unsafe fn function_variable_payload(this: *const Self) -> *const u8 {
        if !Self::has_function_variable(this) {
            return std::ptr::null::<u8>();
        }
        Self::payload(this).add(Self::function_variable_offset(this))
    }

    pub unsafe fn function_variable_info(this: *const Self) -> pair<i32, i32> {
        let ptr = Self::function_variable_payload(this);
        if ptr.is_null() {
            return pair::<i32, i32>::__Cr_new_T_T_155_a811d(variable_allocation_info::NONE, -1);
        }
        DecodeAllocInfo(base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(ptr))
    }

    pub unsafe fn function_variable_name(
        this: *const Self,
    ) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject> {
        let ptr = Self::function_variable_payload(this);
        if ptr.is_null() {
            return internal_Tagged_c3d49::<InternalizedString, Tagged_HeapObject>::new();
        }
        let name_index = base_ReadUnalignedValue_u8_ptr_48_e18b9::<i32>(ptr.offset(kInt32Size as isize));
        let _cmp = CmpGEImpl_i32_i32(name_index, 0);
        rt::check!(_cmp, V8_Fatal, c"name_index >= 0");
        let _cmp = CmpLTImpl_u32_u32(
            name_index as u32,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                DebugScriptScopeInfo::string_table((*this).info_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const FixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(name_index) < info_->string_table()->length().value()");
        CheckedCast_InternalizedString_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                DebugScriptScopeInfo::string_table((*this).info_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                name_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Local Variables Info
    pub unsafe fn variable_count(this: *const Self) -> i32 {
        base_ReadUnalignedValue_u8_ptr_48_daa27::<ScopeRecord>(Self::payload(this)).var_count
    }

    pub unsafe fn variables_payload(this: *const Self) -> *const u8 {
        Self::payload(this).add(Self::variables_offset(this))
    }

    pub unsafe fn variable(this: *const Self, index: i32) -> DebugVariableInfo {
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpLTImpl_i32_i32(index, Self::variable_count(this));
        rt::check!(_cmp, V8_Fatal, c"index < variable_count()");
        let entry_ptr =
            Self::variables_payload(this).add((index as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        let mut entry = base_ReadUnalignedValue_u8_ptr_48_daa27::<DebugVariableEntry>(entry_ptr);
        let _cmp = CmpGEImpl_i32_i32(entry.name_index().read_unaligned(), 0);
        rt::check!(_cmp, V8_Fatal, c"entry.name_index >= 0");
        let _cmp = CmpLTImpl_u32_u32(
            entry.name_index().read_unaligned() as u32,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                DebugScriptScopeInfo::string_table((*this).info_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const FixedArrayBase,
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"static_cast<uint32_t>(entry.name_index) < info_->string_table()->length().value()"
        );
        let name = CheckedCast_InternalizedString_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                DebugScriptScopeInfo::string_table((*this).info_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                entry.name_index().read_unaligned() as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        DebugVariableInfo {
            name,
            location: BitField_VariableLocation_0_4_u16::base_decode_u16_6fadb::<
                { BitField_VariableLocation_0_4_u16::base_kMask_5ba4d },
                { base_kShift_185f4 },
            >(entry.location_mode_flags().read_unaligned()),
            index: entry.slot_index().read_unaligned(),
            mode: BitField_VariableMode_4_4_u16::base_decode_u16_6fadb::<
                { BitField_VariableMode_4_4_u16::base_kMask_7e72e },
                { base_kShift_148a0 },
            >(entry.location_mode_flags().read_unaligned()),
            initializer_position: entry.initializer_position().read_unaligned(),
            is_synthetic: BitField_bool_8_1_u16::base_decode_u16_f6653::<{ BitField_bool_8_1_u16::base_kMask_00557 }>(
                entry.location_mode_flags().read_unaligned(),
            ),
            is_receiver: BitField_bool_9_1_u16::base_decode_u16_f6653::<{ BitField_bool_9_1_u16::base_kMask_182d1 }>(
                entry.location_mode_flags().read_unaligned(),
            ),
            is_hole_initialization_elided: BitField_bool_10_1_u16::base_decode_u16_f6653::<
                { BitField_bool_10_1_u16::base_kMask_67542 },
            >(entry.location_mode_flags().read_unaligned()),
        }
    }
}

pub unsafe fn SerializeDebugScriptScopeInfo(
    isolate: *mut Isolate,
    script_scope: *mut DeclarationScope,
) -> Handle<DebugScriptScopeInfo> {
    let zone = Scope::zone(script_scope as *const Scope);
    let mut string_table = ZoneVector::<*const AstRawString>::new(zone);
    rt::local!(string_map, ZoneAbslFlatHashMap_1a57);
    ZoneAbslFlatHashMap_1a57::internal_ctor_Zone_ptr_usize_f69ab(string_map, zone, 0);
    let _string_map = rt::guard(string_map);
    let get_or_insert_string =
        SerializeDebugScriptScopeInfo_Lambda_462 { string_map, string_table: &raw mut string_table };
    let mut all_scopes = __Cr_vector_Scope_ptr_7c8f0::new();
    let _all_scopes = rt::guard(&raw mut all_scopes);
    let mut scope_to_index = unordered_map_Scope_ptr_i32::new();
    let _scope_to_index = rt::guard(&raw mut scope_to_index);
    let mut collect = SerializeDebugScriptScopeInfo_Lambda_475 {
        all_scopes: &raw mut all_scopes,
        scope_to_index: &raw mut scope_to_index,
    };
    SerializeDebugScriptScopeInfo_Lambda_475::call_Lambda(
        &raw const collect,
        &raw mut collect,
        script_scope as *mut Scope,
    );
    let find_scope_index = SerializeDebugScriptScopeInfo_Lambda_488 { scope_to_index: &raw mut scope_to_index };
    // Stage 1: Pre-calculate exact required byte size and scope offsets.
    let mut total_size = (kInt32Size as usize)
        .wrapping_add(__Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes).wrapping_mul(kUInt32Size as usize));
    let mut offsets = vector_BigO::new();
    let _offsets = rt::guard(&raw mut offsets);
    vector_BigO::__Cr_reserve_usize_4df19(&raw mut offsets, __Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes));
    let mut i: usize = 0;
    while i < __Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes) {
        vector_BigO::__Cr_push_back_T_780bf(&raw mut offsets, checked_cast_u32_CheckOnFailure_usize(total_size));
        total_size = total_size.wrapping_add(size_of::<ScopeRecord>());
        if SerializeDebugScriptScopeInfo_Lambda_488::call(
            &raw const find_scope_index,
            Scope::sibling(*__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i)),
        ) != -1
        {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::NeedsContext(*__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i)) {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::is_declaration_scope(*__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i))
            && DeclarationScope::has_this_declaration(Scope::AsDeclarationScope(
                *__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i),
            ))
        {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::is_declaration_scope(*__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i))
            && !DeclarationScope::arguments(Scope::AsDeclarationScope(*__Cr_vector_Scope_ptr_7c8f0::op_index(
                &raw mut all_scopes,
                i,
            )))
            .is_null()
        {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::is_declaration_scope(*__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i))
            && !DeclarationScope::function_var(Scope::AsDeclarationScope(*__Cr_vector_Scope_ptr_7c8f0::op_index(
                &raw mut all_scopes,
                i,
            )))
            .is_null()
        {
            total_size = total_size.wrapping_add((2 * kInt32Size) as usize);
        }
        let var_count = checked_cast_i32_CheckOnFailure_isize(__Cr_distance_Iterator__Iterator__Iterator__73_ad7c5(
            ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(Scope::locals(
                *__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i),
            )),
            ThreadedListBase_Variable_EmptyBase::end(Scope::locals(*__Cr_vector_Scope_ptr_7c8f0::op_index(
                &raw mut all_scopes,
                i,
            ))),
        ));
        total_size = total_size.wrapping_add((var_count as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        i = i.wrapping_add(1);
    }
    // Stage 2: Allocate a ByteArray and write directly into it with
    // ByteArrayWriter.
    let byte_array = FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        checked_cast_u32_CheckOnFailure_usize(total_size),
        allocation_type::kOld,
        kTaggedAligned,
    );
    let mut header_writer = ByteArrayWriter::new(PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
        byte_array.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
    ) as usize);
    ByteArrayWriter::Write::<i32>(
        &raw mut header_writer,
        checked_cast_i32_CheckOnFailure_usize(__Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes)),
    );
    let mut i: usize = 0;
    while i < __Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes) {
        ByteArrayWriter::Write::<u32>(&raw mut header_writer, *vector_BigO::op_index(&raw mut offsets, i));
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < __Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes) {
        let record = (PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
            byte_array.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
        ) as usize)
            .wrapping_add(*vector_BigO::op_index(&raw mut offsets, i) as usize);
        let scope = *__Cr_vector_Scope_ptr_7c8f0::op_index(&raw mut all_scopes, i);
        let next_sibling =
            SerializeDebugScriptScopeInfo_Lambda_488::call(&raw const find_scope_index, Scope::sibling(scope));
        let has_sibling = next_sibling != -1;
        let needs_context = Scope::NeedsContext(scope);
        let mut has_this_decl = false;
        let mut has_arguments = false;
        let mut has_function_var = false;
        let mut flags: u32 = 0;
        flags = BitField_CodeKind_0_4::base_update_u32_T_a3d73::<
            { BitField_CodeKind_0_4::base_kMask_d6734 },
            { base_kShift_185f4 },
        >(flags, Scope::scope_type(scope));
        flags = BitField_bool_4_1::update_u32_bool::<{ BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
            flags,
            !Scope::inner_scope(scope).is_null(),
        );
        flags = BitField_bool_5_1::update_u32_bool::<{ BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
            flags,
            has_sibling,
        );
        flags = BitField_bool_6_1::update_u32_bool::<{ BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
            flags,
            Scope::is_hidden(scope),
        );
        flags = BitField_bool_7_1::update_u32_LanguageMode::<
            { BitField_bool_7_1::base_kMask_2d0da },
            { base_kShift_0b8df },
        >(flags, Scope::language_mode(scope));
        flags = BitField_bool_8_1::update_u32_bool::<{ BitField_bool_8_1::base_kMask_60a10 }, { base_kShift_20d63 }>(
            flags,
            Scope::is_declaration_scope(scope),
        );
        flags = BitField_bool_11_1::update_u32_bool::<{ BitField_bool_11_1::base_kMask_6d536 }, { base_kShift_59609 }>(
            flags,
            Scope::HasThisReference(scope),
        );
        flags = BitField_bool_14_1::update_u32_bool::<{ BitField_bool_14_1::base_kMask_c30cd }, { base_kShift_af837 }>(
            flags,
            needs_context,
        );
        if Scope::is_declaration_scope(scope) {
            let decl_scope = Scope::AsDeclarationScope(scope);
            has_this_decl = DeclarationScope::has_this_declaration(decl_scope);
            has_arguments = !DeclarationScope::arguments(decl_scope).is_null();
            has_function_var = !DeclarationScope::function_var(decl_scope).is_null();
            flags = BitField_bool_9_1::update_u32_bool::<{ BitField_bool_9_1::base_kMask_fa0a0 }, { base_kShift_2d3a5 }>(
                flags,
                DeclarationScope::is_arrow_scope(decl_scope),
            );
            flags = BitField_bool_10_1::update_u32_bool::<
                { BitField_bool_10_1::base_kMask_687a2 },
                { base_kShift_f0bc7 },
            >(flags, has_this_decl);
            flags = BitField_bool_12_1::update_u32_bool::<
                { BitField_bool_12_1::base_kMask_30aef },
                { base_kShift_46c08 },
            >(flags, DeclarationScope::has_simple_parameters(decl_scope));
            flags = BitField_bool_13_1::update_u32_bool::<
                { BitField_bool_13_1::base_kMask_b12a8 },
                { base_kShift_6949d },
            >(flags, DeclarationScope::sloppy_eval_can_extend_vars(decl_scope));
        }
        flags = BitField_bool_15_1::update_u32_bool::<{ BitField_bool_15_1::base_kMask_bceab }, { base_kShift_c9e3a }>(
            flags,
            has_arguments,
        );
        flags = BitField_bool_16_1::update_u32_bool::<{ BitField_bool_16_1::base_kMask_9e95b }, { base_kShift_21828 }>(
            flags,
            has_function_var,
        );
        let var_count = checked_cast_i32_CheckOnFailure_isize(__Cr_distance_Iterator__Iterator__Iterator__73_ad7c5(
            ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(Scope::locals(scope)),
            ThreadedListBase_Variable_EmptyBase::end(Scope::locals(scope)),
        ));
        let parent_scope_index =
            SerializeDebugScriptScopeInfo_Lambda_488::call(&raw const find_scope_index, Scope::outer_scope(scope));
        let mut writer = ByteArrayWriter::new(record);
        ByteArrayWriter::Write_ScopeRecord(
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
            ByteArrayWriter::Write::<i32>(&raw mut writer, next_sibling);
        }
        if needs_context {
            // We only need the context ID to match DebugScopeInfo against runtime
            // ScopeInfo. V8 omits runtime ScopeInfo for any scope that doesn't need a
            // context so we don't need to waste the bytes.
            ByteArrayWriter::Write::<i32>(&raw mut writer, Scope::UniqueIdInScript(scope));
        }
        if has_this_decl {
            let var = DeclarationScope::receiver(Scope::AsDeclarationScope(scope));
            let info: VariableAllocationInfo = if Variable::location(var) == CONTEXT {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            };
            ByteArrayWriter::Write::<i32>(&raw mut writer, EncodeAllocInfo(info, Variable::index(var)));
        }
        if has_arguments {
            let var = DeclarationScope::arguments(Scope::AsDeclarationScope(scope));
            let info: VariableAllocationInfo = if Variable::location(var) == CONTEXT {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            };
            ByteArrayWriter::Write::<i32>(&raw mut writer, EncodeAllocInfo(info, Variable::index(var)));
        }
        if has_function_var {
            let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
            let info: VariableAllocationInfo = if Variable::location(var) == CONTEXT {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            };
            ByteArrayWriter::Write::<i32>(&raw mut writer, EncodeAllocInfo(info, Variable::index(var)));
            let name_index = SerializeDebugScriptScopeInfo_Lambda_462::call(
                &raw const get_or_insert_string,
                Variable::raw_name(var),
            );
            ByteArrayWriter::Write::<i32>(&raw mut writer, name_index);
        }
        let range_1 = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            // Variables declared in locals() must be statically allocated (or
            // unallocated if unused). They must never require dynamic lookup against
            // an outer context (e.g. VariableLocation::LOOKUP), which would indicate
            // dependence on outer runtime scopes such as WithScopes.
            let raw = Variable::raw_name(var);
            // LINT.IfChange(VariableIsSynthetic)
            // Keep in sync with ScopeInfo::VariableIsSynthetic() in
            // src/objects/scope-info.cc.
            let is_synthetic = !raw.is_null()
                && (AstRawString::IsEmpty(raw)
                    || AstRawString::FirstCharacter(raw) == b'.' as u16
                    || AstRawString::IsPrivateName(raw)
                    || AstRawString::IsOneByteEqualTo(raw, c"this".as_ptr()));
            // LINT.ThenChange(/src/objects/scope-info.cc:VariableIsSynthetic)
            // LINT.IfChange(VariableIsReceiver)
            // Keep in sync with Variable::IsReceiver() in src/ast/variables.h.
            // Variable::IsReceiver() asserts IsParameter() in debug builds.
            let is_receiver = Variable::IsParameter(var) && Variable::IsReceiver(var);
            // LINT.ThenChange(/src/ast/variables.h:VariableIsReceiver)
            let is_hole_initialization_elided =
                Variable::initialization_flag(var) == kNeedsInitialization && !Variable::binding_needs_init(var);
            let mut var_flags: u16 = 0;
            var_flags = BitField_VariableLocation_0_4_u16::update_u16_T::<
                { BitField_VariableLocation_0_4_u16::base_kMask_5ba4d },
                { base_kShift_185f4 },
            >(var_flags, Variable::location(var));
            var_flags = BitField_VariableMode_4_4_u16::update_u16_T::<
                { BitField_VariableMode_4_4_u16::base_kMask_7e72e },
                { base_kShift_148a0 },
            >(var_flags, Variable::mode(var));
            var_flags = BitField_bool_8_1_u16::update_u16_bool::<
                { BitField_bool_8_1_u16::base_kMask_00557 },
                { base_kShift_20d63 },
            >(var_flags, is_synthetic);
            var_flags = BitField_bool_9_1_u16::update_u16_bool::<
                { BitField_bool_9_1_u16::base_kMask_182d1 },
                { base_kShift_2d3a5 },
            >(var_flags, is_receiver);
            var_flags = BitField_bool_10_1_u16::update_u16_bool::<
                { BitField_bool_10_1_u16::base_kMask_67542 },
                { base_kShift_f0bc7 },
            >(var_flags, is_hole_initialization_elided);
            ByteArrayWriter::Write_DebugVariableEntry(&raw mut writer, {
                let mut v_1 = rt::room!(DebugVariableEntry);
                *v_1.slot_index() = Variable::index(var);
                *v_1.location_mode_flags() = var_flags;
                *v_1.initializer_position() = Variable::initializer_position(var);
                *v_1.name_index() = SerializeDebugScriptScopeInfo_Lambda_462::call(
                    &raw const get_or_insert_string,
                    Variable::raw_name(var),
                );
                v_1
            });
            ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
        }
        let expected_size: usize = (if i.wrapping_add(1) < __Cr_vector_Scope_ptr_7c8f0::size(&raw const all_scopes) {
            *vector_BigO::op_index(&raw mut offsets, i.wrapping_add(1)) as usize
        } else {
            total_size
        })
        .wrapping_sub(*vector_BigO::op_index(&raw mut offsets, i) as usize);
        let _cmp = CmpEQImpl_usize_usize(writer.cursor(), record.wrapping_add(expected_size));
        rt::check!(_cmp, V8_Fatal, c"writer.cursor() == record + expected_size");
        i = i.wrapping_add(1);
    }
    let final_string_table: DirectHandle<FixedArray> =
        if ZoneVector::<*const AstRawString>::empty(&raw const string_table) {
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            let string_count =
                checked_cast_u32_CheckOnFailure_usize(ZoneVector::<*const AstRawString>::size(&raw const string_table));
            let table = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string_count,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            for i in 0..string_count {
                let str_ =
                    DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(AstRawString::string(*ZoneVector::<
                        *const AstRawString,
                    >::op_index(
                        &raw mut string_table,
                        i as usize,
                    )));
                rt::check!(
                    IsInternalizedString_Tagged_HeapObject(str_.internal_op_deref_const_6bcd5().base),
                    V8_Fatal,
                    c"IsInternalizedString(*str)"
                );
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    table.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
            }
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(table)
        };
    Factory::NewDebugScriptScopeInfo(
        Isolate::factory(isolate),
        DirectHandle::<ByteArray>::internal_new_T_674_f08ef(byte_array),
        final_string_table,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfo_Lambda_462 {
    pub string_map: *mut ZoneAbslFlatHashMap_1a57,
    pub string_table: *mut ZoneVector<*const AstRawString>,
}

impl SerializeDebugScriptScopeInfo_Lambda_462 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut raw_name: *const AstRawString) -> i32 {
        rt::check!(!raw_name.is_null(), V8_Fatal, c"(raw_name) != nullptr");
        let it = raw_hash_set_6822::container_internal_find_T_3509_c3cd3(
            &raw mut (*(*this).string_map).base.base.base,
            &raw const raw_name,
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<*const AstRawString, i32>,
            HashEq_Hash<*const AstRawString>,
            HashEq_Eq<*const AstRawString>,
            pair<*const AstRawString, i32>,
            map_slot_type<*const AstRawString, i32>,
        >(
            &raw const it,
            &raw_hash_set_6822::end::<map_slot_type<*const AstRawString, i32>>(
                &raw mut (*(*this).string_map).base.base.base,
            ),
        ) {
            return (*raw_hash_set_6822_iterator::op_arrow(&raw const it)).second;
        }
        let mut index =
            checked_cast_i32_CheckOnFailure_usize(ZoneVector::<*const AstRawString>::size((*this).string_table));
        raw_hash_set_6822::emplace_AstRawString_ptr_ref_i32_ref_0(
            &raw mut (*(*this).string_map).base.base.base,
            &raw mut raw_name,
            &raw mut index,
        );
        ZoneVector::<*const AstRawString>::internal_push_back_T_8c5cf((*this).string_table, &raw const raw_name);
        index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfo_Lambda_475 {
    pub all_scopes: *mut __Cr_vector_Scope_ptr_7c8f0,
    pub scope_to_index: *mut unordered_map_Scope_ptr_i32,
}

impl SerializeDebugScriptScopeInfo_Lambda_475 {
    #[inline]
    pub unsafe fn call_Lambda(this: *const Self, self_: *mut Self, mut scope: *mut Scope) {
        let mut index = checked_cast_i32_CheckOnFailure_usize(__Cr_vector_Scope_ptr_7c8f0::size((*this).all_scopes));
        __Cr_vector_Scope_ptr_7c8f0::__Cr_push_back_T_7444b((*this).all_scopes, scope);
        unordered_map_Scope_ptr_i32::__Cr_emplace_T_T_1090_45f15(
            (*this).scope_to_index,
            &raw mut scope,
            &raw mut index,
        );
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            Self::call_Lambda(self_, self_, inner);
            inner = Scope::sibling(inner);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfo_Lambda_488 {
    pub scope_to_index: *mut unordered_map_Scope_ptr_i32,
}

impl SerializeDebugScriptScopeInfo_Lambda_488 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut Scope) -> i32 {
        if s.is_null() {
            return -1;
        }
        let it = unordered_map_Scope_ptr_i32::__Cr_find_T_ce133((*this).scope_to_index, &raw const s);
        if !__Cr_op_eq_T_T_95895::<*mut Scope, i32>(it, unordered_map_Scope_ptr_i32::end((*this).scope_to_index)) {
            (*it.op_arrow()).second
        } else {
            -1
        }
    }
}

pub unsafe fn EnsureDebugScriptScopeInfo(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
) -> Handle<DebugScriptScopeInfo> {
    let cached_info = Debug::GetScriptScopeInfo(Isolate::debug(isolate), script);
    if !cached_info.is_null() {
        return internal_handle_T_Isolate_ptr_72_3c72b::<DebugScriptScopeInfo>(
            cached_info.internal_op_deref_const_6bcd5(),
            isolate,
        );
    }
    rt::check!(
        IsString_Tagged_HeapObject(Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        V8_Fatal,
        c"IsString(script->source())"
    );
    // UnoptimizedCompileFlags::ForScriptCompile automatically initializes flags
    // from the script object:
    // - Sets is_toplevel(true) and preserves REPL and module flags.
    // - Restores outer_language_mode and compilation kind (host, eval, wrapped,
    //   Function constructor).
    // - For wrapped scripts, sets function_syntax_kind to kWrapped and is_eval.
    //
    // Eager compilation ensures all inner function scopes are parsed rather
    // than skipped. Marking as reparse prevents spawning background parallel
    // compile tasks and preserves context allocation flags.
    let mut flags = *UnoptimizedCompileFlags::set_is_eager(
        &mut UnoptimizedCompileFlags::ForScriptCompile(isolate, script.internal_op_deref_const_6bcd5()),
        true,
    );
    UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
    let mut maybe_outer_scope = MaybeDirectHandle::<ScopeInfo>::new();
    if Script::has_eval_from_scope_info(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        maybe_outer_scope =
            MaybeDirectHandle::<ScopeInfo>::new_T_259::<ScopeInfo>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                ScopeInfo,
            >(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                    Script::eval_from_scope_info(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ));
    }
    let mut compile_state = UnoptimizedCompileState::new();
    let _compile_state = rt::guard(&raw mut compile_state);
    rt::local!(reusable_state, ReusableUnoptimizedCompileState);
    ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
    let _reusable_state = rt::guard(reusable_state);
    rt::local!(info, ParseInfo);
    ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
    let _info = rt::guard(info);
    if !ParseProgram_MaybeDirectHandle_ScopeInfo(
        info,
        script,
        maybe_outer_scope,
        isolate,
        StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(false),
    ) {
        return Handle::<DebugScriptScopeInfo>::null();
    }
    let debug_info = SerializeDebugScriptScopeInfo(isolate, FunctionLiteral::scope(ParseInfo::literal(info)));
    Debug::SetScriptScopeInfo(
        Isolate::debug(isolate),
        script,
        DirectHandle::<DebugScriptScopeInfo>::internal_new_T_674_f08ef(debug_info),
    );
    debug_info
}

pub unsafe fn DebugScriptScopeCount(info: internal_Tagged_c3d49<DebugScriptScopeInfo, Tagged_HeapObject>) -> i32 {
    GetScopeCount(info)
}

pub unsafe fn FindClosureScope_i32(
    info: DirectHandle<DebugScriptScopeInfo>,
    start_position: i32,
    end_position: i32,
    scope_type: ScopeType,
) -> __Cr_optional_15d95<DebugScriptScope> {
    // SerializeDebugScriptScopeInfo() emits scopes in DFS pre-order, so scanning
    // the offset table linearly visits the scopes in the same order the AST
    // traversal did.
    let scope_count = DebugScriptScopeCount(info.internal_op_deref_const_6bcd5());
    for i in 0..scope_count {
        let scope = DebugScriptScope::FromIndex(info, i);
        if DebugScriptScope::scope_type(&raw const scope) == scope_type
            && DebugScriptScope::start_position(&raw const scope) == start_position
            && DebugScriptScope::end_position(&raw const scope) == end_position
        {
            return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(scope);
        }
    }
    __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_nullopt_t_7c9c5(nullopt)
}

pub unsafe fn FindClosureScope(
    info: DirectHandle<DebugScriptScopeInfo>,
    shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) -> __Cr_optional_15d95<DebugScriptScope> {
    let scope_type = ScopeInfo::scope_type(SharedFunctionInfo::scope_info(shared.op_arrow()).op_arrow());
    if scope_type != FUNCTION_SCOPE {
        return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(DebugScriptScope::FromIndex(info, 0));
    }
    FindClosureScope_i32(
        info,
        SharedFunctionInfo::StartPosition(shared.op_arrow()),
        SharedFunctionInfo::EndPosition(shared.op_arrow()),
        scope_type,
    )
}

/// Visits all descendants of `scope` and narrows `*best` down to the scope with
/// the tightest bounds around `position`.
pub unsafe fn NarrowToInnermostScope(scope: DebugScriptScope, position: i32, best: *mut DebugScriptScope) {
    let mut child = DebugScriptScope::first_child(&raw const scope);
    while __optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
        &raw const child.base.base.base.base.base,
    ) {
        'next: {
            if DebugScriptScope::is_function_scope(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
                &raw mut child,
            )) {
                break 'next;
            }
            // Update `*best` if `child` contains `position` and is a tighter fit than
            // the currently best scope. Generators have the same source position as
            // the scope they belong to, so we also check for equality.
            if DebugScriptScope::ContainsPosition(
                __Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut child),
                position,
                /* is_closure_found= */ true,
            ) && DebugScriptScope::start_position(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
                &raw mut child,
            )) >= DebugScriptScope::start_position(best)
                && DebugScriptScope::end_position(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
                    &raw mut child,
                )) <= DebugScriptScope::end_position(best)
            {
                *best = *__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut child);
            }
            NarrowToInnermostScope(
                *__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut child),
                position,
                best,
            );
        }
        child = DebugScriptScope::next_sibling(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
            &raw mut child,
        ));
    }
}

pub unsafe fn FindInnermostScope(closure_scope: DebugScriptScope, position: i32) -> DebugScriptScope {
    let mut best = closure_scope;
    NarrowToInnermostScope(closure_scope, position, &raw mut best);
    best
}

pub unsafe fn FindEvalOuterScope(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
) -> __Cr_optional_15d95<DebugScriptScope> {
    if Script::compilation_kind(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        != script_compilation_kind::kDirectEval
        || !Script::has_eval_from_shared(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let outer_shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
        Script::eval_from_shared(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
        outer_shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) {
        return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let outer_script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(outer_shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let outer_info = EnsureDebugScriptScopeInfo(isolate, outer_script);
    if outer_info.base.is_null() {
        return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut closure_scope = FindClosureScope(
        DirectHandle::<DebugScriptScopeInfo>::internal_new_T_674_f08ef(outer_info),
        outer_shared.internal_op_deref_const_6bcd5(),
    );
    if !__optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
        &raw const closure_scope.base.base.base.base.base,
    ) {
        return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(FindInnermostScope(
        *__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut closure_scope),
        Script::GetEvalPosition(isolate, script),
    ))
}

pub unsafe fn IsDebuggerVisibleParent(child: *const DebugScriptScope, parent: *const DebugScriptScope) -> bool {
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
                    if child_var.name.base.base.op_eq::<1>(parent_var.name.base.base) {
                        redeclared = true;
                        break 'outer;
                    }
                }
                c = c.wrapping_add(1);
            }
            if !redeclared {
                return true;
            }
        }
        p = p.wrapping_add(1);
    }
    false
}

/// Structure holding deserialized variable information for debugger inspection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugVariableInfo {
    pub name: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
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
    pub info_: DirectHandle<DebugScriptScopeInfo>,
    pub scope_index_: i32,
    pub offset_: u32,
}

impl DebugScriptScope {
    /// Position & Type Accessors
    #[inline]
    pub unsafe fn info(self) -> DirectHandle<DebugScriptScopeInfo> { self.info_ }

    #[inline]
    pub unsafe fn scope_index(self) -> i32 { self.scope_index_ }

    #[inline]
    pub unsafe fn new(info: DirectHandle<DebugScriptScopeInfo>, scope_index: i32, offset: u32) -> Self {
        Self { info_: info, scope_index_: scope_index, offset_: offset }
    }
}
