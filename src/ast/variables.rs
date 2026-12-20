// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/variables.cc, src/ast/variables.h

use crate::src::ast::ast::Next_2;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::Scope;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_7, BitFieldBool10U16, BitFieldBool11U16,
    BitFieldForceHoleInitializationFlag, BitFieldHoleCheckState, BitFieldInitializationFlag12, BitFieldIsStaticFlag14,
    BitFieldMaybeAssignedFlag13, BitFieldU8_0_8, BitFieldVariableKind, BitFieldVariableLocation7,
    BitFieldVariableMode0U16,
};
use crate::src::common::globals::{
    InitializationFlag, IsStaticFlag, LanguageMode, MaybeAssignedFlag, NO_SOURCE_POSITION, VariableKind,
    VariableLocation, VariableMode, is_dynamic_variable_mode, is_immutable_lexical_variable_mode, is_strict,
};
use crate::src::handles::handles::Handle;
use crate::src::objects::string::InternalizedString;
use crate::src::zone::zone_containers::ZoneVector;

/// The AST refers to variables via VariableProxies - placeholders for the actual
/// variables. Variables themselves are never directly referred to from the AST,
/// they are maintained by scopes, and referred to from VariableProxies and Slots
/// after binding and variable allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub scope: *mut Scope,
    pub name: *const AstRawString,
    /// If this field is set, this variable references the stored locally bound
    /// variable, but it might be shadowed by variable bindings introduced by with
    /// blocks or sloppy 'eval' calls between the reference scope (inclusive) and
    /// the binding scope (exclusive).
    pub local_if_not_shadowed: *mut Variable,
    pub next: *mut Variable,
    pub index: i32,
    pub initializer_position: i32,
    pub bit_field: u16,
    pub hole_check_analysis_bit_field: u16,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HoleCheckState {
    Uncached = 0,
    Force = 1,
    Skip = 2,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForceHoleInitializationFlag {
    HoleInitializationNotForced = 0,
    HasHoleCheckUseInDifferentClosureScope = 1 << 0,
    HasHoleCheckUseInSameClosureScope = 1 << 1,
    HasHoleCheckUseInUnknownScope,
}

impl Variable {
    #[inline]
    pub unsafe fn new(
        scope: *mut Scope,
        name: *const AstRawString,
        mode: VariableMode,
        kind: VariableKind,
        initialization_flag: InitializationFlag,
        maybe_assigned_flag: MaybeAssignedFlag,
        is_static_flag: IsStaticFlag,
    ) -> Self {
        // Var declared variables never need initialization.
        Self {
            scope,
            name,
            local_if_not_shadowed: std::ptr::null_mut::<Self>(),
            next: std::ptr::null_mut::<Self>(),
            index: -1,
            initializer_position: NO_SOURCE_POSITION,
            bit_field: BitFieldMaybeAssignedFlag13::encode_maybe_assigned_flag_13(maybe_assigned_flag)
                | BitFieldInitializationFlag12::encode_initialization_flag(initialization_flag)
                | BitFieldVariableMode0U16::encode_variable_mode::<{ BIT_FIELD_SHIFT_0 }>(mode)
                | BitFieldBool11U16::encode_bool_3::<{ BIT_FIELD_SHIFT_11 }>(false)
                | BitFieldBool10U16::encode_bool_3::<{ BIT_FIELD_SHIFT_10 }>(false)
                | BitFieldVariableLocation7::encode_variable_location::<{ BIT_FIELD_SHIFT_7 }>(
                    VariableLocation::UNALLOCATED,
                )
                | BitFieldVariableKind::encode_variable_kind(kind)
                | BitFieldIsStaticFlag14::encode_is_static_flag(is_static_flag),
            hole_check_analysis_bit_field: BitFieldU8_0_8::encode_u8_0(Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX)
                | BitFieldForceHoleInitializationFlag::encode_force_hole_initialization_flag(
                    ForceHoleInitializationFlag::HoleInitializationNotForced,
                ),
        }
    }

    /// The source code for an eval() call may refer to a variable that is
    /// in an outer scope about which we don't know anything (it may not
    /// be the script scope). scope() is nullptr in that case. Currently the
    /// scope is only used to follow the context chain length.
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope }

    /// This is for adjusting the scope of temporaries used when desugaring
    /// parameter initializers.
    #[inline]
    pub unsafe fn set_scope(this: *mut Self, scope: *mut Scope) { (*this).scope = scope; }

    #[inline]
    pub unsafe fn name(this: *const Self) -> Handle<InternalizedString> { AstRawString::string((*this).name) }

    #[inline]
    pub unsafe fn raw_name(this: *const Self) -> *const AstRawString { (*this).name }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> VariableMode {
        BitFieldVariableMode0U16::decode_u16_3::<{ BitFieldVariableMode0U16::MASK_VARIABLE_MODE }, { BIT_FIELD_SHIFT_0 }>(
            (*this).bit_field,
        )
    }

    #[inline]
    pub unsafe fn set_mode(this: *mut Self, mode: VariableMode) {
        (*this).bit_field = BitFieldVariableMode0U16::update_u16::<
            { BitFieldVariableMode0U16::MASK_VARIABLE_MODE },
            { BIT_FIELD_SHIFT_0 },
        >((*this).bit_field, mode);
    }

    #[inline]
    pub unsafe fn set_is_static_flag(this: *mut Self, is_static_flag: IsStaticFlag) {
        (*this).bit_field = BitFieldIsStaticFlag14::update_u16::<{ BitFieldIsStaticFlag14::MASK_IS_STATIC_FLAG }, 0>(
            (*this).bit_field,
            is_static_flag,
        );
    }

    #[inline]
    pub unsafe fn is_static_flag(this: *const Self) -> IsStaticFlag {
        BitFieldIsStaticFlag14::decode_is_static_flag((*this).bit_field)
    }

    #[inline]
    pub unsafe fn is_static(this: *const Self) -> bool { matches!(Self::is_static_flag(this), IsStaticFlag::Static) }

    #[inline]
    pub unsafe fn has_forced_context_allocation(this: *const Self) -> bool {
        BitFieldBool10U16::decode_u16::<{ BitFieldBool10U16::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn force_context_allocation(this: *mut Self) {
        (*this).bit_field = BitFieldBool10U16::update_u16::<{ BitFieldBool10U16::MASK_BOOL }, { BIT_FIELD_SHIFT_10 }>(
            (*this).bit_field,
            true,
        );
    }

    #[inline]
    pub unsafe fn is_used(this: *mut Self) -> bool {
        BitFieldBool11U16::decode_u16::<{ BitFieldBool11U16::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn set_is_used(this: *mut Self) {
        (*this).bit_field = BitFieldBool11U16::update_u16::<{ BitFieldBool11U16::MASK_BOOL }, { BIT_FIELD_SHIFT_11 }>(
            (*this).bit_field,
            true,
        );
    }

    #[inline]
    pub unsafe fn maybe_assigned(this: *const Self) -> MaybeAssignedFlag {
        BitFieldMaybeAssignedFlag13::decode_maybe_assigned_flag((*this).bit_field)
    }

    #[inline]
    pub unsafe fn set_maybe_assigned(this: *mut Self) {
        (*this).bit_field = BitFieldMaybeAssignedFlag13::update_u16::<
            { BitFieldMaybeAssignedFlag13::MASK_MAYBE_ASSIGNED_FLAG },
            0,
        >((*this).bit_field, MaybeAssignedFlag::MaybeAssigned);
    }

    #[inline]
    pub unsafe fn set_maybe_assigned_2(this: *mut Self) {
        if is_immutable_lexical_variable_mode(Self::mode(this)) {
            return;
        }
        // Private names are only initialized once by us.
        if AstRawString::is_private_name((*this).name) {
            return;
        }
        // If this variable is dynamically shadowing another variable, then that
        // variable could also be assigned (in the non-shadowing case).
        if Self::has_local_if_not_shadowed(this) {
            // Avoid repeatedly marking the same tree of variables by only recursing
            // when this variable's maybe_assigned status actually changes.
            if matches!(Self::maybe_assigned(this), MaybeAssignedFlag::NotAssigned) {
                Self::set_maybe_assigned_2(Self::local_if_not_shadowed(this));
            }
        }
        Self::set_maybe_assigned(this);
    }

    #[inline]
    pub unsafe fn initializer_position(this: *mut Self) -> i32 { (*this).initializer_position }

    #[inline]
    pub unsafe fn set_initializer_position(this: *mut Self, pos: i32) { (*this).initializer_position = pos; }

    #[inline]
    pub unsafe fn is_unallocated(this: *const Self) -> bool {
        matches!(Self::location(this), VariableLocation::UNALLOCATED)
    }

    #[inline]
    pub unsafe fn is_parameter(this: *const Self) -> bool {
        matches!(Self::location(this), VariableLocation::PARAMETER)
    }

    #[inline]
    pub unsafe fn is_stack_local(this: *const Self) -> bool { matches!(Self::location(this), VariableLocation::LOCAL) }

    #[inline]
    pub unsafe fn is_stack_allocated(this: *const Self) -> bool {
        Self::is_parameter(this) || Self::is_stack_local(this)
    }

    #[inline]
    pub unsafe fn is_context_slot(this: *const Self) -> bool {
        matches!(Self::location(this), VariableLocation::CONTEXT)
    }

    #[inline]
    pub unsafe fn is_lookup_slot(this: *const Self) -> bool { matches!(Self::location(this), VariableLocation::LOOKUP) }

    #[inline]
    pub unsafe fn is_dynamic(this: *const Self) -> bool { is_dynamic_variable_mode(Self::mode(this)) }

    /// Returns the InitializationFlag this Variable was created with.
    /// Scope analysis may allow us to relax this initialization
    /// requirement, which will be reflected in the return value of
    /// binding_needs_init().
    #[inline]
    pub unsafe fn initialization_flag(this: *const Self) -> InitializationFlag {
        BitFieldInitializationFlag12::decode_initialization_flag((*this).bit_field)
    }

    /// Whether this variable needs to be initialized with the hole at
    /// declaration time. Only returns valid results after scope analysis.
    #[inline]
    pub unsafe fn binding_needs_init(this: *const Self) -> bool {
        // Always initialize if hole initialization was forced during
        // scope analysis.
        if Self::is_hole_initialization_forced(this) {
            return true;
        }
        // If initialization was not forced, no need for initialization
        // for stack allocated variables, since update_needs_hole_check()
        // in scopes.cc has proven that no VariableProxy refers to
        // this variable in such a way that a runtime hole check
        // would be generated.
        if Self::is_stack_allocated(this) {
            return false;
        }
        // Otherwise, defer to the flag set when this Variable was constructed.
        matches!(Self::initialization_flag(this), InitializationFlag::NeedsInitialization)
    }
}

impl HoleCheckState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn hole_check_state(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Variable {
    #[inline]
    pub unsafe fn hole_check_state(this: *const Self) -> HoleCheckState {
        BitFieldHoleCheckState::decode_hole_check_state((*this).hole_check_analysis_bit_field)
    }

    #[inline]
    pub unsafe fn set_hole_check_state(this: *mut Self, state: HoleCheckState) {
        (*this).hole_check_analysis_bit_field = BitFieldHoleCheckState::update_u16::<
            { BitFieldHoleCheckState::MASK_HOLE_CHECK_STATE },
            0,
        >((*this).hole_check_analysis_bit_field, state);
    }
}

impl ForceHoleInitializationFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn force_hole_initialization_flag(number: u32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Variable {
    #[inline]
    pub unsafe fn force_hole_initialization_flag_field(this: *const Self) -> ForceHoleInitializationFlag {
        BitFieldForceHoleInitializationFlag::decode_force_hole_initialization_flag(
            (*this).hole_check_analysis_bit_field,
        )
    }

    #[inline]
    pub unsafe fn is_hole_initialization_forced(this: *const Self) -> bool {
        !matches!(
            Self::force_hole_initialization_flag_field(this),
            ForceHoleInitializationFlag::HoleInitializationNotForced
        )
    }

    #[inline]
    pub unsafe fn has_hole_check_use_in_same_closure_scope(this: *const Self) -> bool {
        (Self::force_hole_initialization_flag_field(this) as i32
            & ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope as i32)
            != 0
    }

    /// Called during scope analysis when a VariableProxy is found to
    /// reference this Variable in such a way that a hole check will
    /// be required at runtime.
    #[inline]
    pub unsafe fn force_hole_initialization(this: *mut Self, flag: ForceHoleInitializationFlag) {
        (*this).hole_check_analysis_bit_field |=
            BitFieldForceHoleInitializationFlag::encode_force_hole_initialization_flag(flag);
    }

    /// The 0th index is reserved for bindings for which the BytecodeGenerator
    /// should not elide hole checks, such as for bindings beyond the first N-1.
    ///
    /// This index in the bitmap must always be 0.
    pub const UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX: u8 = 0;

    pub const HOLE_CHECK_BITMAP_BITS: u8 = 64;

    #[inline]
    pub unsafe fn reset_hole_check_bitmap_index(this: *mut Self) {
        (*this).hole_check_analysis_bit_field = BitFieldU8_0_8::update_u16::<{ BitFieldU8_0_8::MASK_U8 }, 0>(
            (*this).hole_check_analysis_bit_field,
            Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX,
        );
    }

    #[inline]
    pub unsafe fn remember_hole_check_in_bitmap(this: *mut Self, bitmap: *mut usize, list: *mut ZoneVector<*mut Self>) {
        let mut index = Self::hole_check_bitmap_index(this);
        if index == Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX {
            index = ZoneVector::<*mut Self>::size(list).wrapping_add(1) as u8;
            // The bitmap is full.
            if index == Self::HOLE_CHECK_BITMAP_BITS {
                return;
            }
            Self::assign_hole_check_bitmap_index(this, list, index);
        }
        *bitmap |= 1usize.wrapping_shl(index as u32);
    }

    #[inline]
    pub unsafe fn has_remembered_hole_check(this: *const Self, bitmap: usize) -> bool {
        let index = Self::hole_check_bitmap_index(this);
        let result = (bitmap & 1usize.wrapping_shl(index as u32)) != 0;
        result
    }

    #[inline]
    pub unsafe fn throw_on_const_assignment(this: *const Self, language_mode: LanguageMode) -> bool {
        !matches!(Self::kind(this), VariableKind::SLOPPY_FUNCTION_NAME_VARIABLE) || is_strict(language_mode)
    }

    #[inline]
    pub unsafe fn is_this(this: *const Self) -> bool { matches!(Self::kind(this), VariableKind::THIS_VARIABLE) }

    #[inline]
    pub unsafe fn is_parameter_2(this: *const Self) -> bool {
        matches!(Self::kind(this), VariableKind::PARAMETER_VARIABLE)
    }

    #[inline]
    pub unsafe fn is_sloppy_block_function(this: *mut Self) -> bool {
        matches!(Self::kind(this), VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE)
    }

    #[inline]
    pub unsafe fn local_if_not_shadowed(this: *const Self) -> *mut Self { (*this).local_if_not_shadowed }

    #[inline]
    pub unsafe fn has_local_if_not_shadowed(this: *const Self) -> bool { !(*this).local_if_not_shadowed.is_null() }

    #[inline]
    pub unsafe fn set_local_if_not_shadowed(this: *mut Self, local: *mut Self) {
        (*this).local_if_not_shadowed = local;
    }

    #[inline]
    pub unsafe fn location(this: *const Self) -> VariableLocation {
        BitFieldVariableLocation7::decode_u16_2::<
            { BitFieldVariableLocation7::MASK_VARIABLE_LOCATION },
            { BIT_FIELD_SHIFT_7 },
        >((*this).bit_field)
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> VariableKind {
        BitFieldVariableKind::decode_variable_kind((*this).bit_field)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index }

    /// LINT.IfChange(VariableIsReceiver)
    #[inline]
    pub unsafe fn is_receiver(this: *const Self) -> bool { (*this).index == -1 }

    // LINT.ThenChange(/src/debug/debug-scope-info.cc:VariableIsReceiver)

    /// LINT.IfChange(VariableIsExport)
    #[inline]
    pub unsafe fn is_export(this: *const Self) -> bool { Self::index(this) > 0 }

    // LINT.ThenChange(/src/debug/debug-scope-info.h:VariableIsExport)

    #[inline]
    pub unsafe fn allocate_to(this: *mut Self, location: VariableLocation, index: i32) {
        (*this).bit_field = BitFieldVariableLocation7::update_u16::<
            { BitFieldVariableLocation7::MASK_VARIABLE_LOCATION },
            { BIT_FIELD_SHIFT_7 },
        >((*this).bit_field, location);
        (*this).index = index;
    }

    #[inline]
    pub unsafe fn make_parameter_non_simple(this: *mut Self) {
        (*this).bit_field = BitFieldVariableMode0U16::update_u16::<
            { BitFieldVariableMode0U16::MASK_VARIABLE_MODE },
            { BIT_FIELD_SHIFT_0 },
        >((*this).bit_field, VariableMode::Let);
        (*this).bit_field = BitFieldInitializationFlag12::update_u16::<
            { BitFieldInitializationFlag12::MASK_INITIALIZATION_FLAG },
            0,
        >((*this).bit_field, InitializationFlag::NeedsInitialization);
        // It's possible a parameter hasn't been used but when we introduce
        // temporaries, it will be used in the initialization block.
        Self::set_is_used(this);
    }

    #[inline]
    pub unsafe fn default_initialization_flag(mode: VariableMode) -> InitializationFlag {
        if matches!(mode, VariableMode::Var) {
            InitializationFlag::CreatedInitialized
        } else {
            InitializationFlag::NeedsInitialization
        }
    }

    #[inline]
    pub unsafe fn hole_check_bitmap_index(this: *const Self) -> u8 {
        BitFieldU8_0_8::decode_u8_0((*this).hole_check_analysis_bit_field)
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }
}

impl Next_2 for Variable {
    #[inline(always)]
    unsafe fn next(this: *mut Self) -> *mut *mut Variable { Variable::next(this) }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, other: T);
}

impl Variable {
    // ----------------------------------------------------------------------------
    // Implementation Variable.

    pub unsafe fn construct(this: *mut Self, other: *mut Self) {
        (*this).scope = (*other).scope;
        (*this).name = (*other).name;
        (*this).local_if_not_shadowed = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
        (*this).index = (*other).index;
        (*this).initializer_position = (*other).initializer_position;
        (*this).bit_field = (*other).bit_field;
    }
}

impl Construct<*mut Variable> for Variable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, other: *mut Self) { Variable::construct(this, other) }
}

impl Variable {
    pub unsafe fn is_global_object_property(this: *const Self) -> bool {
        // Temporaries are never global, they must always be allocated in the
        // activation frame.
        (is_dynamic_variable_mode(Self::mode(this)) || matches!(Self::mode(this), VariableMode::Var))
            && !(*this).scope.is_null()
            && Scope::is_script_scope((*this).scope)
    }

    /// True for 'let' and 'const' variables declared in the script scope of a REPL
    /// script.
    pub unsafe fn is_repl_global(this: *const Self) -> bool {
        Scope::is_repl_mode_scope(Self::scope(this))
            && (matches!(Self::mode(this), VariableMode::Let)
                || matches!(Self::mode(this), VariableMode::Const)
                || matches!(Self::mode(this), VariableMode::Using)
                || matches!(Self::mode(this), VariableMode::AwaitUsing))
    }

    /// Rewrites the VariableLocation of repl script scope 'lets' to REPL_GLOBAL.
    pub unsafe fn rewrite_location_for_repl(this: *mut Self) {
        if matches!(Self::mode(this), VariableMode::Let)
            || matches!(Self::mode(this), VariableMode::Const)
            || matches!(Self::mode(this), VariableMode::Using)
            || matches!(Self::mode(this), VariableMode::AwaitUsing)
        {
            (*this).bit_field = BitFieldVariableLocation7::update_u16::<
                { BitFieldVariableLocation7::MASK_VARIABLE_LOCATION },
                { BIT_FIELD_SHIFT_7 },
            >((*this).bit_field, VariableLocation::REPL_GLOBAL);
        }
    }

    pub unsafe fn assign_hole_check_bitmap_index(this: *mut Self, list: *mut ZoneVector<*mut Self>, next_index: u8) {
        (*this).hole_check_analysis_bit_field = BitFieldU8_0_8::update_u16::<{ BitFieldU8_0_8::MASK_U8 }, 0>(
            (*this).hole_check_analysis_bit_field,
            next_index,
        );
        ZoneVector::<*mut Self>::push_back_move(list, &mut { this });
    }
}
