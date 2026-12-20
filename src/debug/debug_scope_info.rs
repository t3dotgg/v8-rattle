// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-info.cc, src/debug/debug-scope-info.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::distance::__Cr_distance_Iterator__Iterator__Iterator__73_ad7c5;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_LanguageMode_7_1, BitField_ScopeType_0_4, BitField_VariableLocation_0_4_u16,
    BitField_VariableMode_4_4_u16, BitField_bool_10_1, BitField_bool_10_1_u16, BitField_bool_11_1, BitField_bool_12_1,
    BitField_bool_13_1, BitField_bool_14_1, BitField_bool_15_1, BitField_bool_16_1, BitField_bool_4_1,
    BitField_bool_5_1, BitField_bool_6_1, BitField_bool_8_1, BitField_bool_8_1_u16, BitField_bool_9_1,
    BitField_bool_9_1_u16,
};
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::memory::{
    ReadUnalignedValue_DebugVariableEntry_u8_ptr, ReadUnalignedValue_ScopeRecord_u8_ptr, ReadUnalignedValue_i32_u8_ptr,
    ReadUnalignedValue_u32_u8_ptr, WriteUnalignedValue_DebugVariableEntry, WriteUnalignedValue_ScopeRecord,
    WriteUnalignedValue_i32, WriteUnalignedValue_u32,
};
use crate::src::base::numerics::safe_conversions::{
    checked_cast_i32_CheckOnFailure_isize, checked_cast_i32_CheckOnFailure_usize, checked_cast_u32_CheckOnFailure_usize,
};
use crate::src::base::strong_alias::{ReportStatisticsMode, SafeHeapObjectSize};
use crate::src::base::threaded_list::{ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_};
use crate::src::common::globals::{
    AllocationHint, BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, CONTEXT, EVAL_SCOPE, FUNCTION_SCOPE, LanguageMode,
    MODULE_SCOPE, REPL_MODE_SCOPE, SCRIPT_SCOPE, ScopeType, VariableAllocationInfo, VariableLocation, VariableMode,
    WITH_SCOPE, allocation_type, kInt32Size, kNeedsInitialization, kTaggedAligned, kUInt32Size,
    variable_allocation_info,
};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_DebugScriptScope, optional_DebugScriptScope};
use crate::src::copies::lib::__utility::pair::pair_VariableAllocationInfo_i32;
use crate::src::copies::lib::__vector::vector::{vector_Scope_ptr, vector_u32};
use crate::src::copies::lib::unordered_map::{op_eq___hash_map_iterator_497e_ref, unordered_map_Scope_ptr_i32};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_4fbd2, raw_hash_set_6822, raw_hash_set_6822_iterator,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_ByteArray, DirectHandle_DebugScriptScopeInfo, DirectHandle_FixedArray,
    DirectHandle_InternalizedString, DirectHandle_Script, DirectHandle_SharedFunctionInfo, Handle_DebugScriptScopeInfo,
    direct_handle_ScopeInfo, handle_DebugScriptScopeInfo,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_ScopeInfo;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_ScopeInfo_Object_Tagged, Cast_Script_HeapObject_Tagged, CheckedCast_InternalizedString_Object_Tagged,
};
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::objects::heap_object::{
    IsInternalizedString_Tagged_HeapObject, IsScript_Tagged_HeapObject, IsString_Tagged_HeapObject,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, script_compilation_kind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    Tagged_DebugScriptScopeInfo, Tagged_InternalizedString, Tagged_Object, Tagged_SharedFunctionInfo,
};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseProgram_MaybeDirectHandle_ScopeInfo;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMap_1a57, ZoneVector_const_AstRawString_ptr};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeRecord {
    pub start_position: i32,
    pub end_position: i32,
    pub parent_scope_index: i32,
    pub flags: u32,
    // The number of declarations in a single scope is not bounded by anything
    // the parser enforces, so this routinely exceeds 2^16 for generated code.
    pub var_count: i32,
}

// Packed so that the entry stays 14 bytes instead of being padded to 16. The
// struct is only ever read and written as a whole via
// base::ReadUnalignedValue/base::WriteUnalignedValue, so the reduced alignment
// is unobservable and no member address is ever taken.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugVariableEntry {
    pub slot_index_bytes: [u8; 4],
    pub location_mode_flags_bytes: [u8; 2],
    pub initializer_position_bytes: [u8; 4],
    pub name_index_bytes: [u8; 4],
}

impl DebugVariableEntry {
    // Variable::index(): a context slot, a stack slot or a parameter index.
    // Context and stack slots grow with the scope's variable count and do
    // exceed 2^16. Negative values are meaningful: -1 for unallocated variables
    // and for the receiver, and module imports use negative indices.
    #[inline(always)]
    pub unsafe fn slot_index(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn location_mode_flags(&self) -> *mut u16 { (&raw const *self as *mut u8).add(4) as *mut u16 }

    #[inline(always)]
    pub unsafe fn initializer_position(&self) -> *mut i32 { (&raw const *self as *mut u8).add(6) as *mut i32 }

    #[inline(always)]
    pub unsafe fn name_index(&self) -> *mut i32 { (&raw const *self as *mut u8).add(10) as *mut i32 }
}

// Encodes receiver, arguments, or function variable allocation info into a
// 32-bit word:
// - Bits 0..1: VariableAllocationInfo (NONE, STACK, CONTEXT, UNUSED)
// - Bits 2..31: 30-bit signed slot/parameter index
//
// In V8, stack-allocated receiver variables have parameter index -1 (allocated
// via DeclarationScope::AllocateReceiver). Therefore, the index field is
// treated as a signed two's-complement integer, requiring sign-extension upon
// decoding.
//
// A 16-bit word is not enough: context slot indices are only bounded by the
// number of variables in the scope, and DeclarationScope::AllocateLocals()
// deliberately allocates the function variable last, giving it the highest
// index in its scope.
pub const kAllocInfoIndexShift: i32 = 2;

pub const kMaxAllocInfoIndex: i32 = (1 << 29) - 1;

pub unsafe fn EncodeAllocInfo(info: VariableAllocationInfo, index: i32) -> i32 {
    let _cmp = CmpLEImpl_i32_i32(index, kMaxAllocInfoIndex);
    rt::check!(_cmp, V8_Fatal, c"index <= kMaxAllocInfoIndex");
    ((index as u32).wrapping_shl(kAllocInfoIndexShift as u32) | info as u32) as i32
}

pub unsafe fn DecodeAllocInfo(val: i32) -> pair_VariableAllocationInfo_i32 {
    // C++20 guarantees an arithmetic (sign-extending) shift for signed types.
    pair_VariableAllocationInfo_i32::new_VariableAllocationInfo_i32_0(
        val & 3,
        val.wrapping_shr(kAllocInfoIndexShift as u32),
    )
}

pub unsafe fn GetScopeCount(info: Tagged_DebugScriptScopeInfo) -> i32 {
    let bytes = DebugScriptScopeInfo::numeric_data(info.op_arrow());
    ReadUnalignedValue_i32_u8_ptr(PrimitiveArrayBase_ByteArray_u8::begin(
        bytes.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
    ))
}

pub unsafe fn GetScopeOffset(info: Tagged_DebugScriptScopeInfo, scope_index: i32) -> u32 {
    let _cmp = CmpGEImpl_i32_i32(scope_index, 0);
    rt::check!(_cmp, V8_Fatal, c"scope_index >= 0");
    let _cmp = CmpLTImpl_i32_i32(scope_index, GetScopeCount(info));
    rt::check!(_cmp, V8_Fatal, c"scope_index < GetScopeCount(info)");
    let ptr = PrimitiveArrayBase_ByteArray_u8::begin(
        DebugScriptScopeInfo::numeric_data(info.op_arrow()).op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
    )
    .offset(kInt32Size as isize)
    .offset(scope_index.wrapping_mul(kUInt32Size) as isize) as *const u8;
    ReadUnalignedValue_u32_u8_ptr(ptr)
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
    pub unsafe fn Write_i32(this: *mut Self, value: i32) {
        WriteUnalignedValue_i32((*this).cursor_, value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<i32>());
    }

    #[inline]
    pub unsafe fn Write_u32(this: *mut Self, value: u32) {
        WriteUnalignedValue_u32((*this).cursor_, value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<u32>());
    }

    #[inline]
    pub unsafe fn Write_DebugVariableEntry(this: *mut Self, value: DebugVariableEntry) {
        WriteUnalignedValue_DebugVariableEntry((*this).cursor_, value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<DebugVariableEntry>());
    }

    #[inline]
    pub unsafe fn Write_ScopeRecord(this: *mut Self, value: *const ScopeRecord) {
        WriteUnalignedValue_ScopeRecord((*this).cursor_, *value);
        (*this).cursor_ = (*this).cursor_.wrapping_add(size_of::<ScopeRecord>());
    }

    #[inline]
    pub unsafe fn cursor(self) -> usize { self.cursor_ }
}

impl DebugScriptScope {
    pub unsafe fn payload(this: *const Self) -> *const u8 {
        PrimitiveArrayBase_ByteArray_u8::begin(
            DebugScriptScopeInfo::numeric_data((*this).info_.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut PrimitiveArrayBase_ByteArray_u8,
        )
        .offset((*this).offset_ as isize)
    }

    pub unsafe fn flags(this: *const Self) -> u32 { ReadUnalignedValue_ScopeRecord_u8_ptr(Self::payload(this)).flags }

    pub unsafe fn FromIndex(info: DirectHandle_DebugScriptScopeInfo, scope_index: i32) -> Self {
        let _cmp = CmpGEImpl_i32_i32(scope_index, 0);
        rt::check!(_cmp, V8_Fatal, c"scope_index >= 0");
        let _cmp = CmpLTImpl_i32_i32(scope_index, GetScopeCount(info.op_deref()));
        rt::check!(_cmp, V8_Fatal, c"scope_index < GetScopeCount(*info)");
        let offset = GetScopeOffset(info.op_deref(), scope_index);
        Self::new(info, scope_index, offset)
    }

    pub unsafe fn parent(this: *const Self) -> optional_DebugScriptScope {
        let parent_idx = Self::parent_index(this);
        if parent_idx == -1 {
            return optional_DebugScriptScope::new(nullopt);
        }
        optional_DebugScriptScope::new_DebugScriptScope_0(Self::FromIndex((*this).info_, parent_idx))
    }

    pub unsafe fn first_child(this: *const Self) -> optional_DebugScriptScope {
        if !BitField_bool_4_1::decode(Self::flags(this)) {
            return optional_DebugScriptScope::new(nullopt);
        }
        optional_DebugScriptScope::new_DebugScriptScope_0(Self::FromIndex(
            (*this).info_,
            (*this).scope_index_.wrapping_add(1),
        ))
    }

    pub unsafe fn next_sibling(this: *const Self) -> optional_DebugScriptScope {
        if !BitField_bool_5_1::decode(Self::flags(this)) {
            return optional_DebugScriptScope::new(nullopt);
        }
        let sibling_ptr: *const u8 = Self::payload(this).add(Self::next_sibling_offset(this));
        let sibling_idx = ReadUnalignedValue_i32_u8_ptr(sibling_ptr);
        optional_DebugScriptScope::new_DebugScriptScope_0(Self::FromIndex((*this).info_, sibling_idx))
    }

    pub unsafe fn start_position(this: *const Self) -> i32 {
        ReadUnalignedValue_ScopeRecord_u8_ptr(Self::payload(this)).start_position
    }

    pub unsafe fn end_position(this: *const Self) -> i32 {
        ReadUnalignedValue_ScopeRecord_u8_ptr(Self::payload(this)).end_position
    }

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
        ReadUnalignedValue_ScopeRecord_u8_ptr(Self::payload(this)).parent_scope_index
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType { BitField_ScopeType_0_4::decode(Self::flags(this)) }

    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        Self::scope_type(this) == SCRIPT_SCOPE || Self::scope_type(this) == REPL_MODE_SCOPE
    }

    pub unsafe fn is_function_scope(this: *const Self) -> bool { Self::scope_type(this) == FUNCTION_SCOPE }

    pub unsafe fn is_block_scope(this: *const Self) -> bool {
        Self::scope_type(this) == BLOCK_SCOPE || Self::scope_type(this) == CLASS_SCOPE
    }

    pub unsafe fn is_declaration_scope(this: *const Self) -> bool { BitField_bool_8_1::decode(Self::flags(this)) }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        BitField_LanguageMode_7_1::decode(Self::flags(this))
    }

    pub unsafe fn is_arrow_scope(this: *const Self) -> bool { BitField_bool_9_1::decode(Self::flags(this)) }

    pub unsafe fn is_class_scope(this: *const Self) -> bool { Self::scope_type(this) == CLASS_SCOPE }

    pub unsafe fn is_with_scope(this: *const Self) -> bool { Self::scope_type(this) == WITH_SCOPE }

    pub unsafe fn is_module_scope(this: *const Self) -> bool { Self::scope_type(this) == MODULE_SCOPE }

    pub unsafe fn is_eval_scope(this: *const Self) -> bool { Self::scope_type(this) == EVAL_SCOPE }

    pub unsafe fn is_catch_scope(this: *const Self) -> bool { Self::scope_type(this) == CATCH_SCOPE }

    pub unsafe fn is_repl_mode_scope(this: *const Self) -> bool { Self::scope_type(this) == REPL_MODE_SCOPE }

    pub unsafe fn is_hidden(this: *const Self) -> bool { BitField_bool_6_1::decode(Self::flags(this)) }

    pub unsafe fn has_this_declaration(this: *const Self) -> bool { BitField_bool_10_1::decode(Self::flags(this)) }

    pub unsafe fn has_this_reference(this: *const Self) -> bool { BitField_bool_11_1::decode(Self::flags(this)) }

    pub unsafe fn has_simple_parameters(this: *const Self) -> bool { BitField_bool_12_1::decode(Self::flags(this)) }

    pub unsafe fn has_arguments(this: *const Self) -> bool { BitField_bool_15_1::decode(Self::flags(this)) }

    pub unsafe fn has_function_variable(this: *const Self) -> bool { BitField_bool_16_1::decode(Self::flags(this)) }

    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        BitField_bool_13_1::decode(Self::flags(this))
    }

    pub unsafe fn needs_context(this: *const Self) -> bool { BitField_bool_14_1::decode(Self::flags(this)) }

    pub unsafe fn next_sibling_offset(this: *const Self) -> usize { size_of::<ScopeRecord>() }

    pub unsafe fn context_id_offset(this: *const Self) -> usize {
        Self::next_sibling_offset(this).wrapping_add(if BitField_bool_5_1::decode(Self::flags(this)) {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn receiver_info_offset(this: *const Self) -> usize {
        Self::context_id_offset(this).wrapping_add(if BitField_bool_14_1::decode(Self::flags(this)) {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn arguments_info_offset(this: *const Self) -> usize {
        Self::receiver_info_offset(this).wrapping_add(if BitField_bool_10_1::decode(Self::flags(this)) {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn function_variable_offset(this: *const Self) -> usize {
        Self::arguments_info_offset(this).wrapping_add(if BitField_bool_15_1::decode(Self::flags(this)) {
            kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn variables_offset(this: *const Self) -> usize {
        Self::function_variable_offset(this).wrapping_add(if BitField_bool_16_1::decode(Self::flags(this)) {
            2 * kInt32Size
        } else {
            0i32
        } as usize)
    }

    pub unsafe fn record_size(this: *const Self) -> usize {
        Self::variables_offset(this)
            .wrapping_add((Self::variable_count(this) as usize).wrapping_mul(size_of::<DebugVariableEntry>()))
    }

    pub unsafe fn unique_id_in_script(this: *const Self) -> i32 {
        if !Self::needs_context(this) {
            return -3;
        }
        ReadUnalignedValue_i32_u8_ptr(Self::payload(this).add(Self::context_id_offset(this)))
    }

    pub unsafe fn receiver_info(this: *const Self) -> pair_VariableAllocationInfo_i32 {
        if !Self::has_this_declaration(this) {
            return pair_VariableAllocationInfo_i32::new_VariableAllocationInfo_i32_0(
                variable_allocation_info::NONE,
                -1,
            );
        }
        DecodeAllocInfo(ReadUnalignedValue_i32_u8_ptr(Self::payload(this).add(Self::receiver_info_offset(this))))
    }

    pub unsafe fn arguments_info(this: *const Self) -> pair_VariableAllocationInfo_i32 {
        if !Self::has_arguments(this) {
            return pair_VariableAllocationInfo_i32::new_VariableAllocationInfo_i32_0(
                variable_allocation_info::NONE,
                -1,
            );
        }
        DecodeAllocInfo(ReadUnalignedValue_i32_u8_ptr(Self::payload(this).add(Self::arguments_info_offset(this))))
    }

    pub unsafe fn function_variable_payload(this: *const Self) -> *const u8 {
        if !Self::has_function_variable(this) {
            return std::ptr::null::<u8>();
        }
        Self::payload(this).add(Self::function_variable_offset(this))
    }

    pub unsafe fn function_variable_info(this: *const Self) -> pair_VariableAllocationInfo_i32 {
        let ptr = Self::function_variable_payload(this);
        if ptr.is_null() {
            return pair_VariableAllocationInfo_i32::new_VariableAllocationInfo_i32_0(
                variable_allocation_info::NONE,
                -1,
            );
        }
        DecodeAllocInfo(ReadUnalignedValue_i32_u8_ptr(ptr))
    }

    pub unsafe fn function_variable_name(this: *const Self) -> Tagged_InternalizedString {
        let ptr = Self::function_variable_payload(this);
        if ptr.is_null() {
            return Tagged_InternalizedString::new();
        }
        let name_index = ReadUnalignedValue_i32_u8_ptr(ptr.offset(kInt32Size as isize));
        let _cmp = CmpGEImpl_i32_i32(name_index, 0);
        rt::check!(_cmp, V8_Fatal, c"name_index >= 0");
        let _cmp = CmpLTImpl_u32_u32(
            name_index as u32,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*DebugScriptScopeInfo::string_table((*this).info_.op_arrow().op_arrow().op_arrow())
                    .op_arrow())
                .base
                .base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(name_index) < info_->string_table()->length().value()");
        CheckedCast_InternalizedString_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                DebugScriptScopeInfo::string_table((*this).info_.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                name_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn variable_count(this: *const Self) -> i32 {
        ReadUnalignedValue_ScopeRecord_u8_ptr(Self::payload(this)).var_count
    }

    pub unsafe fn variables_payload(this: *const Self) -> *const u8 {
        Self::payload(this).add(Self::variables_offset(this))
    }

    pub unsafe fn variable(this: *const Self, index: i32) -> DebugVariableInfo {
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpLTImpl_i32_i32(index, Self::variable_count(this));
        rt::check!(_cmp, V8_Fatal, c"index < variable_count()");
        let entry_ptr: *const u8 =
            Self::variables_payload(this).add((index as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        let mut entry = ReadUnalignedValue_DebugVariableEntry_u8_ptr(entry_ptr);
        let _cmp = CmpGEImpl_i32_i32(entry.name_index().read_unaligned(), 0);
        rt::check!(_cmp, V8_Fatal, c"entry.name_index >= 0");
        let _cmp = CmpLTImpl_u32_u32(
            entry.name_index().read_unaligned() as u32,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*DebugScriptScopeInfo::string_table((*this).info_.op_arrow().op_arrow().op_arrow())
                    .op_arrow())
                .base
                .base,
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"static_cast<uint32_t>(entry.name_index) < info_->string_table()->length().value()"
        );
        let name = CheckedCast_InternalizedString_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                DebugScriptScopeInfo::string_table((*this).info_.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                entry.name_index().read_unaligned() as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        DebugVariableInfo {
            name,
            location: BitField_VariableLocation_0_4_u16::decode(entry.location_mode_flags().read_unaligned()),
            index: entry.slot_index().read_unaligned(),
            mode: BitField_VariableMode_4_4_u16::decode(entry.location_mode_flags().read_unaligned()),
            initializer_position: entry.initializer_position().read_unaligned(),
            is_synthetic: BitField_bool_8_1_u16::decode(entry.location_mode_flags().read_unaligned()),
            is_receiver: BitField_bool_9_1_u16::decode(entry.location_mode_flags().read_unaligned()),
            is_hole_initialization_elided: BitField_bool_10_1_u16::decode(entry.location_mode_flags().read_unaligned()),
        }
    }
}

pub unsafe fn SerializeDebugScriptScopeInfo(
    isolate: *mut Isolate,
    script_scope: *mut DeclarationScope,
) -> Handle_DebugScriptScopeInfo {
    let zone = Scope::zone(script_scope as *const Scope);
    let mut string_table = ZoneVector_const_AstRawString_ptr::new(zone);
    rt::local!(string_map, ZoneAbslFlatHashMap_1a57);
    ZoneAbslFlatHashMap_1a57::ctor(string_map, zone, 0);
    let _string_map = rt::guard(string_map);
    let get_or_insert_string =
        SerializeDebugScriptScopeInfo_Lambda_462 { string_map, string_table: &raw mut string_table };
    let mut all_scopes = vector_Scope_ptr::new();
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
    let mut total_size: usize = (kInt32Size as usize)
        .wrapping_add(vector_Scope_ptr::size(&raw const all_scopes).wrapping_mul(kUInt32Size as usize));
    let mut offsets = vector_u32::new();
    let _offsets = rt::guard(&raw mut offsets);
    vector_u32::reserve(&raw mut offsets, vector_Scope_ptr::size(&raw const all_scopes));
    let mut i: usize = 0;
    while i < vector_Scope_ptr::size(&raw const all_scopes) {
        vector_u32::__Cr_push_back_u32_ref_6578c(
            &raw mut offsets,
            &mut checked_cast_u32_CheckOnFailure_usize(total_size),
        );
        total_size = total_size.wrapping_add(size_of::<ScopeRecord>());
        if SerializeDebugScriptScopeInfo_Lambda_488::call(
            &raw const find_scope_index,
            Scope::sibling(*vector_Scope_ptr::op_index(&raw mut all_scopes, i)),
        ) != -1
        {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::NeedsContext(*vector_Scope_ptr::op_index(&raw mut all_scopes, i)) {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::is_declaration_scope(*vector_Scope_ptr::op_index(&raw mut all_scopes, i))
            && DeclarationScope::has_this_declaration(Scope::AsDeclarationScope(*vector_Scope_ptr::op_index(
                &raw mut all_scopes,
                i,
            )))
        {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::is_declaration_scope(*vector_Scope_ptr::op_index(&raw mut all_scopes, i))
            && !DeclarationScope::arguments(Scope::AsDeclarationScope(*vector_Scope_ptr::op_index(
                &raw mut all_scopes,
                i,
            )))
            .is_null()
        {
            total_size = total_size.wrapping_add(kInt32Size as usize);
        }
        if Scope::is_declaration_scope(*vector_Scope_ptr::op_index(&raw mut all_scopes, i))
            && !DeclarationScope::function_var(Scope::AsDeclarationScope(*vector_Scope_ptr::op_index(
                &raw mut all_scopes,
                i,
            )))
            .is_null()
        {
            total_size = total_size.wrapping_add((2 * kInt32Size) as usize);
        }
        let var_count = checked_cast_i32_CheckOnFailure_isize(__Cr_distance_Iterator__Iterator__Iterator__73_ad7c5(
            ThreadedListBase_Variable_EmptyBase::begin(Scope::locals(*vector_Scope_ptr::op_index(
                &raw mut all_scopes,
                i,
            ))),
            ThreadedListBase_Variable_EmptyBase::end(Scope::locals(*vector_Scope_ptr::op_index(
                &raw mut all_scopes,
                i,
            ))),
        ));
        total_size = total_size.wrapping_add((var_count as usize).wrapping_mul(size_of::<DebugVariableEntry>()));
        i = i.wrapping_add(1);
    }
    // Stage 2: Allocate a ByteArray and write directly into it with
    // ByteArrayWriter.
    let byte_array = FactoryBase_Factory::NewByteArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        checked_cast_u32_CheckOnFailure_usize(total_size),
        allocation_type::kOld,
        kTaggedAligned,
    );
    let mut header_writer = ByteArrayWriter::new(PrimitiveArrayBase_ByteArray_u8::begin(
        byte_array.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
    ) as usize);
    ByteArrayWriter::Write_i32(
        &raw mut header_writer,
        checked_cast_i32_CheckOnFailure_usize(vector_Scope_ptr::size(&raw const all_scopes)),
    );
    let mut i: usize = 0;
    while i < vector_Scope_ptr::size(&raw const all_scopes) {
        ByteArrayWriter::Write_u32(&raw mut header_writer, *vector_u32::op_index(&raw mut offsets, i));
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < vector_Scope_ptr::size(&raw const all_scopes) {
        let record: usize = (PrimitiveArrayBase_ByteArray_u8::begin(
            byte_array.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
        ) as usize)
            .wrapping_add(*vector_u32::op_index(&raw mut offsets, i) as usize);
        let scope = *vector_Scope_ptr::op_index(&raw mut all_scopes, i);
        let next_sibling =
            SerializeDebugScriptScopeInfo_Lambda_488::call(&raw const find_scope_index, Scope::sibling(scope));
        let has_sibling: bool = next_sibling != -1;
        let needs_context = Scope::NeedsContext(scope);
        let mut has_this_decl: bool = false;
        let mut has_arguments: bool = false;
        let mut has_function_var: bool = false;
        let mut flags: u32 = 0;
        flags = BitField_ScopeType_0_4::update(flags, Scope::scope_type(scope));
        flags = BitField_bool_4_1::update(flags, !Scope::inner_scope(scope).is_null());
        flags = BitField_bool_5_1::update(flags, has_sibling);
        flags = BitField_bool_6_1::update(flags, Scope::is_hidden(scope));
        flags = BitField_LanguageMode_7_1::update(flags, Scope::language_mode(scope));
        flags = BitField_bool_8_1::update(flags, Scope::is_declaration_scope(scope));
        flags = BitField_bool_11_1::update(flags, Scope::HasThisReference(scope));
        flags = BitField_bool_14_1::update(flags, needs_context);
        if Scope::is_declaration_scope(scope) {
            let decl_scope = Scope::AsDeclarationScope(scope);
            has_this_decl = DeclarationScope::has_this_declaration(decl_scope);
            has_arguments = !DeclarationScope::arguments(decl_scope).is_null();
            has_function_var = !DeclarationScope::function_var(decl_scope).is_null();
            flags = BitField_bool_9_1::update(flags, DeclarationScope::is_arrow_scope(decl_scope));
            flags = BitField_bool_10_1::update(flags, has_this_decl);
            flags = BitField_bool_12_1::update(flags, DeclarationScope::has_simple_parameters(decl_scope));
            flags = BitField_bool_13_1::update(flags, DeclarationScope::sloppy_eval_can_extend_vars(decl_scope));
        }
        flags = BitField_bool_15_1::update(flags, has_arguments);
        flags = BitField_bool_16_1::update(flags, has_function_var);
        let var_count = checked_cast_i32_CheckOnFailure_isize(__Cr_distance_Iterator__Iterator__Iterator__73_ad7c5(
            ThreadedListBase_Variable_EmptyBase::begin(Scope::locals(scope)),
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
            ByteArrayWriter::Write_i32(&raw mut writer, next_sibling);
        }
        if needs_context {
            // We only need the context ID to match DebugScopeInfo against runtime
            // ScopeInfo. V8 omits runtime ScopeInfo for any scope that doesn't need a
            // context so we don't need to waste the bytes.
            ByteArrayWriter::Write_i32(&raw mut writer, Scope::UniqueIdInScript(scope));
        }
        if has_this_decl {
            let var = DeclarationScope::receiver(Scope::AsDeclarationScope(scope));
            let info: VariableAllocationInfo = if Variable::location(var) == CONTEXT {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            };
            ByteArrayWriter::Write_i32(&raw mut writer, EncodeAllocInfo(info, Variable::index(var)));
        }
        if has_arguments {
            let var = DeclarationScope::arguments(Scope::AsDeclarationScope(scope));
            let info: VariableAllocationInfo = if Variable::location(var) == CONTEXT {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            };
            ByteArrayWriter::Write_i32(&raw mut writer, EncodeAllocInfo(info, Variable::index(var)));
        }
        if has_function_var {
            let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
            let info: VariableAllocationInfo = if Variable::location(var) == CONTEXT {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            };
            ByteArrayWriter::Write_i32(&raw mut writer, EncodeAllocInfo(info, Variable::index(var)));
            let name_index = SerializeDebugScriptScopeInfo_Lambda_462::call(
                &raw const get_or_insert_string,
                Variable::raw_name(var),
            );
            ByteArrayWriter::Write_i32(&raw mut writer, name_index);
        }
        let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            let raw = Variable::raw_name(var);
            // LINT.IfChange(VariableIsSynthetic)
            // Keep in sync with ScopeInfo::VariableIsSynthetic() in
            // src/objects/scope-info.cc.
            let is_synthetic: bool = !raw.is_null()
                && (AstRawString::IsEmpty(raw)
                    || AstRawString::FirstCharacter(raw) == b'.' as u16
                    || AstRawString::IsPrivateName(raw)
                    || AstRawString::IsOneByteEqualTo(raw, c"this".as_ptr()));
            // LINT.ThenChange(/src/objects/scope-info.cc:VariableIsSynthetic)
            // LINT.IfChange(VariableIsReceiver)
            // Keep in sync with Variable::IsReceiver() in src/ast/variables.h.
            // Variable::IsReceiver() asserts IsParameter() in debug builds.
            let is_receiver: bool = Variable::IsParameter(var) && Variable::IsReceiver(var);
            // LINT.ThenChange(/src/ast/variables.h:VariableIsReceiver)
            let is_hole_initialization_elided: bool =
                Variable::initialization_flag(var) == kNeedsInitialization && !Variable::binding_needs_init(var);
            let mut var_flags: u16 = 0;
            var_flags = BitField_VariableLocation_0_4_u16::update(var_flags, Variable::location(var));
            var_flags = BitField_VariableMode_4_4_u16::update(var_flags, Variable::mode(var));
            var_flags = BitField_bool_8_1_u16::update(var_flags, is_synthetic);
            var_flags = BitField_bool_9_1_u16::update(var_flags, is_receiver);
            var_flags = BitField_bool_10_1_u16::update(var_flags, is_hole_initialization_elided);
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
            ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        let expected_size: usize = (if i.wrapping_add(1) < vector_Scope_ptr::size(&raw const all_scopes) {
            *vector_u32::op_index(&raw mut offsets, i.wrapping_add(1)) as usize
        } else {
            total_size
        })
        .wrapping_sub(*vector_u32::op_index(&raw mut offsets, i) as usize);
        let _cmp = CmpEQImpl_usize_usize(writer.cursor(), record.wrapping_add(expected_size));
        rt::check!(_cmp, V8_Fatal, c"writer.cursor() == record + expected_size");
        i = i.wrapping_add(1);
    }
    let final_string_table: DirectHandle_FixedArray =
        if ZoneVector_const_AstRawString_ptr::empty(&raw const string_table) {
            DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ))
        } else {
            let string_count =
                checked_cast_u32_CheckOnFailure_usize(ZoneVector_const_AstRawString_ptr::size(&raw const string_table));
            let table = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string_count,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            for i in 0..string_count {
                let str_ = DirectHandle_InternalizedString::new_InternalizedString(AstRawString::string(
                    *ZoneVector_const_AstRawString_ptr::op_index(&raw mut string_table, i as usize),
                ));
                rt::check!(
                    IsInternalizedString_Tagged_HeapObject(str_.op_deref().base),
                    V8_Fatal,
                    c"IsInternalizedString(*str)"
                );
                TaggedArrayBase_FixedArray_Object::set(
                    table.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
            DirectHandle_FixedArray::new_FixedArray(table)
        };
    Factory::NewDebugScriptScopeInfo(
        Isolate::factory(isolate),
        DirectHandle_ByteArray::new_ByteArray(byte_array),
        final_string_table,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfo_Lambda_462 {
    pub string_map: *mut ZoneAbslFlatHashMap_1a57,
    pub string_table: *mut ZoneVector_const_AstRawString_ptr,
}

impl SerializeDebugScriptScopeInfo_Lambda_462 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut raw_name: *const AstRawString) -> i32 {
        rt::check!(!raw_name.is_null(), V8_Fatal, c"(raw_name) != nullptr");
        let it = raw_hash_set_6822::find_const_AstRawString_ptr(
            &raw mut (*(*this).string_map).base.base.base,
            &raw const raw_name,
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_4fbd2(
            &raw const it,
            &raw_hash_set_6822::end(&raw mut (*(*this).string_map).base.base.base),
        ) {
            return (*raw_hash_set_6822_iterator::op_arrow(&raw const it)).second;
        }
        let mut index =
            checked_cast_i32_CheckOnFailure_usize(ZoneVector_const_AstRawString_ptr::size((*this).string_table));
        raw_hash_set_6822::emplace_AstRawString_ptr_ref_i32_ref_0(
            &raw mut (*(*this).string_map).base.base.base,
            &raw mut raw_name,
            &raw mut index,
        );
        ZoneVector_const_AstRawString_ptr::push_back((*this).string_table, &raw const raw_name);
        index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDebugScriptScopeInfo_Lambda_475 {
    pub all_scopes: *mut vector_Scope_ptr,
    pub scope_to_index: *mut unordered_map_Scope_ptr_i32,
}

impl SerializeDebugScriptScopeInfo_Lambda_475 {
    #[inline]
    pub unsafe fn call_Lambda(this: *const Self, self_: *mut Self, mut scope: *mut Scope) {
        let mut index = checked_cast_i32_CheckOnFailure_usize(vector_Scope_ptr::size((*this).all_scopes));
        vector_Scope_ptr::push_back((*this).all_scopes, &raw const scope);
        unordered_map_Scope_ptr_i32::emplace_Scope_ptr_ref_i32_ref(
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
        let it = unordered_map_Scope_ptr_i32::find((*this).scope_to_index, &raw const s);
        if !op_eq___hash_map_iterator_497e_ref(it, unordered_map_Scope_ptr_i32::end((*this).scope_to_index)) {
            (*it.op_arrow()).second
        } else {
            -1
        }
    }
}

pub unsafe fn EnsureDebugScriptScopeInfo(
    isolate: *mut Isolate,
    script: DirectHandle_Script,
) -> Handle_DebugScriptScopeInfo {
    let cached_info = Debug::GetScriptScopeInfo(Isolate::debug(isolate), script);
    if !cached_info.is_null() {
        return handle_DebugScriptScopeInfo(cached_info.op_deref(), isolate);
    }
    rt::check!(
        IsString_Tagged_HeapObject(Script::source(script.op_arrow().op_arrow().op_arrow()).base),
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
        &mut UnoptimizedCompileFlags::ForScriptCompile(isolate, script.op_deref()),
        true,
    );
    UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
    let mut maybe_outer_scope = MaybeDirectHandle_ScopeInfo::new();
    if Script::has_eval_from_scope_info(script.op_arrow().op_arrow().op_arrow()) {
        maybe_outer_scope = MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(direct_handle_ScopeInfo(
            Cast_ScopeInfo_Object_Tagged(
                Script::eval_from_scope_info(script.op_arrow().op_arrow().op_arrow()),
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
        ReportStatisticsMode::new(false),
    ) {
        return Handle_DebugScriptScopeInfo::null();
    }
    let debug_info = SerializeDebugScriptScopeInfo(isolate, FunctionLiteral::scope(ParseInfo::literal(info)));
    Debug::SetScriptScopeInfo(
        Isolate::debug(isolate),
        script,
        DirectHandle_DebugScriptScopeInfo::new_DebugScriptScopeInfo(debug_info),
    );
    debug_info
}

pub unsafe fn DebugScriptScopeCount(info: Tagged_DebugScriptScopeInfo) -> i32 { GetScopeCount(info) }

pub unsafe fn FindClosureScope_i32(
    info: DirectHandle_DebugScriptScopeInfo,
    start_position: i32,
    end_position: i32,
    scope_type: ScopeType,
) -> optional_DebugScriptScope {
    // SerializeDebugScriptScopeInfo() emits scopes in DFS pre-order, so scanning
    // the offset table linearly visits the scopes in the same order the AST
    // traversal did.
    let scope_count = DebugScriptScopeCount(info.op_deref());
    for i in 0..scope_count {
        let scope = DebugScriptScope::FromIndex(info, i);
        if DebugScriptScope::scope_type(&raw const scope) == scope_type
            && DebugScriptScope::start_position(&raw const scope) == start_position
            && DebugScriptScope::end_position(&raw const scope) == end_position
        {
            return optional_DebugScriptScope::new_DebugScriptScope_0(scope);
        }
    }
    optional_DebugScriptScope::new(nullopt)
}

pub unsafe fn FindClosureScope(
    info: DirectHandle_DebugScriptScopeInfo,
    shared: Tagged_SharedFunctionInfo,
) -> optional_DebugScriptScope {
    let scope_type = ScopeInfo::scope_type(SharedFunctionInfo::scope_info(shared.op_arrow()).op_arrow());
    if scope_type != FUNCTION_SCOPE {
        return optional_DebugScriptScope::new_DebugScriptScope_0(DebugScriptScope::FromIndex(info, 0));
    }
    FindClosureScope_i32(
        info,
        SharedFunctionInfo::StartPosition(shared.op_arrow()),
        SharedFunctionInfo::EndPosition(shared.op_arrow()),
        scope_type,
    )
}

// Visits all descendants of `scope` and narrows `*best` down to the scope with
// the tightest bounds around `position`.
pub unsafe fn NarrowToInnermostScope(scope: DebugScriptScope, position: i32, best: *mut DebugScriptScope) {
    let mut child = DebugScriptScope::first_child(&raw const scope);
    while __optional_storage_base_DebugScriptScope::has_value(&raw const child.base.base.base.base.base) {
        'next: {
            if DebugScriptScope::is_function_scope(optional_DebugScriptScope::op_arrow(&raw mut child)) {
                break 'next;
            }
            // Update `*best` if `child` contains `position` and is a tighter fit than
            // the currently best scope. Generators have the same source position as
            // the scope they belong to, so we also check for equality.
            if DebugScriptScope::ContainsPosition(optional_DebugScriptScope::op_arrow(&raw mut child), position, true)
                && DebugScriptScope::start_position(optional_DebugScriptScope::op_arrow(&raw mut child))
                    >= DebugScriptScope::start_position(best)
                && DebugScriptScope::end_position(optional_DebugScriptScope::op_arrow(&raw mut child))
                    <= DebugScriptScope::end_position(best)
            {
                *best = *optional_DebugScriptScope::op_deref(&raw mut child);
            }
            NarrowToInnermostScope(*optional_DebugScriptScope::op_deref(&raw mut child), position, best);
        }
        child = DebugScriptScope::next_sibling(optional_DebugScriptScope::op_arrow(&raw mut child));
    }
}

pub unsafe fn FindInnermostScope(closure_scope: DebugScriptScope, position: i32) -> DebugScriptScope {
    let mut best = closure_scope;
    NarrowToInnermostScope(closure_scope, position, &raw mut best);
    best
}

pub unsafe fn FindEvalOuterScope(isolate: *mut Isolate, script: DirectHandle_Script) -> optional_DebugScriptScope {
    if Script::compilation_kind(script.op_arrow().op_arrow().op_arrow()) != script_compilation_kind::kDirectEval
        || !Script::has_eval_from_shared(script.op_arrow().op_arrow().op_arrow())
    {
        return optional_DebugScriptScope::new(nullopt);
    }
    let outer_shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        Script::eval_from_shared(script.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(outer_shared.op_arrow().op_arrow().op_arrow())) {
        return optional_DebugScriptScope::new(nullopt);
    }
    let outer_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(outer_shared.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let outer_info = EnsureDebugScriptScopeInfo(isolate, outer_script);
    if outer_info.base.is_null() {
        return optional_DebugScriptScope::new(nullopt);
    }
    let mut closure_scope = FindClosureScope(
        DirectHandle_DebugScriptScopeInfo::new_DebugScriptScopeInfo(outer_info),
        outer_shared.op_deref(),
    );
    if !__optional_storage_base_DebugScriptScope::has_value(&raw const closure_scope.base.base.base.base.base) {
        return optional_DebugScriptScope::new(nullopt);
    }
    optional_DebugScriptScope::new_DebugScriptScope_0(FindInnermostScope(
        *optional_DebugScriptScope::op_deref(&raw mut closure_scope),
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
            let mut redeclared: bool = false;
            let mut c: i32 = 0;
            'outer: while c < DebugScriptScope::variable_count(child) {
                'next2: {
                    let child_var = DebugScriptScope::variable(child, c);
                    if child_var.is_synthetic {
                        break 'next2;
                    }
                    if child_var.name.base.base.op_eq_1_usize(parent_var.name.base.base) {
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

// Structure holding deserialized variable information for debugger inspection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugVariableInfo {
    pub name: Tagged_InternalizedString,
    pub location: VariableLocation,
    pub index: i32,
    pub mode: VariableMode,
    pub initializer_position: i32,
    pub is_synthetic: bool,
    pub is_receiver: bool,
    pub is_hole_initialization_elided: bool,
}

impl DebugVariableInfo {
    // LINT.IfChange(VariableIsExport)
    #[inline]
    pub unsafe fn is_export(this: *const Self) -> bool { (*this).index > 0 }
}

// Stack-allocated cursor for navigating and querying serialized scope trees
// stored in DebugScriptScopeInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScriptScope {
    pub info_: DirectHandle_DebugScriptScopeInfo,
    pub scope_index_: i32,
    pub offset_: u32,
}

impl DebugScriptScope {
    // Position & Type Accessors
    #[inline]
    pub unsafe fn info(self) -> DirectHandle_DebugScriptScopeInfo { self.info_ }

    #[inline]
    pub unsafe fn scope_index(self) -> i32 { self.scope_index_ }

    #[inline]
    pub unsafe fn new(info: DirectHandle_DebugScriptScopeInfo, scope_index: i32, offset: u32) -> Self {
        Self { info_: info, scope_index_: scope_index, offset_: offset }
    }
}
