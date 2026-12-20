// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/variables.cc, src/ast/variables.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::Scope;
use crate::src::base::bit_field::{
    BitField_HoleCheckState_10_2_u16, BitField_InitializationFlag_12_1_u16, BitField_IsStaticFlag_14_1_u16,
    BitField_MaybeAssignedFlag_13_1_u16, BitField_VariableKind_4_3_u16, BitField_VariableLocation_0_4_u16,
    BitField_VariableLocation_7_3_u16, BitField_bool_10_1_u16, BitField_bool_11_1_u16, BitField_dd00,
    BitField_u8_0_8_u16, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4, base_kShift_46c08, base_kShift_59609,
    base_kShift_6949d, base_kShift_af837, base_kShift_f0bc7,
};
use crate::src::common::globals::{
    CONTEXT, InitializationFlag, IsDynamicVariableMode, IsImmutableLexicalVariableMode, IsStaticFlag, LOCAL, LOOKUP,
    LanguageMode, MaybeAssignedFlag, PARAMETER, PARAMETER_VARIABLE, REPL_GLOBAL, SLOPPY_BLOCK_FUNCTION_VARIABLE,
    SLOPPY_FUNCTION_NAME_VARIABLE, THIS_VARIABLE, UNALLOCATED, VariableKind, VariableLocation, VariableMode,
    is_static_flag, is_strict, kCreatedInitialized, kMaybeAssigned, kNeedsInitialization, kNoSourcePosition,
    variable_mode,
};
use crate::src::handles::handles::Handle;
use crate::src::objects::string::InternalizedString;
use crate::src::zone::zone_containers::ZoneVector;

impl Variable {
    // ----------------------------------------------------------------------------
    // Implementation Variable.

    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).scope_ = (*other).scope_;
        (*this).name_ = (*other).name_;
        (*this).local_if_not_shadowed_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).index_ = (*other).index_;
        (*this).initializer_position_ = (*other).initializer_position_;
        (*this).bit_field_ = (*other).bit_field_;
    }

    pub unsafe fn IsGlobalObjectProperty(this: *const Self) -> bool {
        // Temporaries are never global, they must always be allocated in the
        // activation frame.
        (IsDynamicVariableMode(Self::mode(this)) || Self::mode(this) == variable_mode::kVar)
            && !(*this).scope_.is_null()
            && Scope::is_script_scope((*this).scope_)
    }

    /// True for 'let' and 'const' variables declared in the script scope of a REPL
    /// script.
    pub unsafe fn IsReplGlobal(this: *const Self) -> bool {
        Scope::is_repl_mode_scope(Self::scope(this))
            && (Self::mode(this) == variable_mode::kLet
                || Self::mode(this) == variable_mode::kConst
                || Self::mode(this) == variable_mode::kUsing
                || Self::mode(this) == variable_mode::kAwaitUsing)
    }

    /// Rewrites the VariableLocation of repl script scope 'lets' to REPL_GLOBAL.
    pub unsafe fn RewriteLocationForRepl(this: *mut Self) {
        if Self::mode(this) == variable_mode::kLet
            || Self::mode(this) == variable_mode::kConst
            || Self::mode(this) == variable_mode::kUsing
            || Self::mode(this) == variable_mode::kAwaitUsing
        {
            (*this).bit_field_ = BitField_VariableLocation_7_3_u16::update_u16_T::<
                { BitField_VariableLocation_7_3_u16::base_kMask_abdd2 },
                { base_kShift_0b8df },
            >((*this).bit_field_, REPL_GLOBAL);
        }
    }

    pub unsafe fn AssignHoleCheckBitmapIndex(this: *mut Self, list: *mut ZoneVector<*mut Self>, next_index: u8) {
        (*this).hole_check_analysis_bit_field_ = BitField_u8_0_8_u16::update_u16_T::<
            { BitField_u8_0_8_u16::base_kMask_ca3d4 },
            { base_kShift_185f4 },
        >((*this).hole_check_analysis_bit_field_, next_index);
        ZoneVector::<*mut Self>::internal_push_back_T_ed28d(list, &mut { this });
    }
}

/// The AST refers to variables via VariableProxies - placeholders for the actual
/// variables. Variables themselves are never directly referred to from the AST,
/// they are maintained by scopes, and referred to from VariableProxies and Slots
/// after binding and variable allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub scope_: *mut Scope,
    pub name_: *const AstRawString,
    /// If this field is set, this variable references the stored locally bound
    /// variable, but it might be shadowed by variable bindings introduced by with
    /// blocks or sloppy 'eval' calls between the reference scope (inclusive) and
    /// the binding scope (exclusive).
    pub local_if_not_shadowed_: *mut Variable,
    pub next_: *mut Variable,
    pub index_: i32,
    pub initializer_position_: i32,
    pub bit_field_: u16,
    pub hole_check_analysis_bit_field_: u16,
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
            scope_: scope,
            name_: name,
            local_if_not_shadowed_: std::ptr::null_mut::<Self>(),
            next_: std::ptr::null_mut::<Self>(),
            index_: -1,
            initializer_position_: kNoSourcePosition,
            bit_field_: BitField_MaybeAssignedFlag_13_1_u16::base_encode_T_c4259::<{ base_kShift_6949d }>(
                maybe_assigned_flag,
            ) | BitField_InitializationFlag_12_1_u16::base_encode_T_c4259::<{ base_kShift_46c08 }>(
                initialization_flag,
            ) | BitField_VariableLocation_0_4_u16::base_encode_T_c4259::<{ base_kShift_185f4 }>(mode)
                | BitField_bool_11_1_u16::base_encode_bool_8529b::<{ base_kShift_59609 }>(false)
                | BitField_bool_10_1_u16::base_encode_bool_8529b::<{ base_kShift_f0bc7 }>(false)
                | BitField_VariableLocation_7_3_u16::base_encode_T_c4259::<{ base_kShift_0b8df }>(UNALLOCATED)
                | BitField_VariableKind_4_3_u16::base_encode_T_c4259::<{ base_kShift_148a0 }>(kind)
                | BitField_IsStaticFlag_14_1_u16::base_encode_T_c4259::<{ base_kShift_af837 }>(is_static_flag),
            hole_check_analysis_bit_field_: BitField_u8_0_8_u16::base_encode_T_c4259::<{ base_kShift_185f4 }>(
                Self::kUncacheableHoleCheckBitmapIndex,
            ) | BitField_dd00::encode_ForceHoleInitializationFlag(
                Self::kHoleInitializationNotForced,
            ),
        }
    }

    /// The source code for an eval() call may refer to a variable that is
    /// in an outer scope about which we don't know anything (it may not
    /// be the script scope). scope() is nullptr in that case. Currently the
    /// scope is only used to follow the context chain length.
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope_ }

    /// This is for adjusting the scope of temporaries used when desugaring
    /// parameter initializers.
    #[inline]
    pub unsafe fn set_scope(this: *mut Self, scope: *mut Scope) { (*this).scope_ = scope; }

    #[inline]
    pub unsafe fn name(this: *const Self) -> Handle<InternalizedString> { AstRawString::string((*this).name_) }

    #[inline]
    pub unsafe fn raw_name(this: *const Self) -> *const AstRawString { (*this).name_ }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> VariableMode {
        BitField_VariableLocation_0_4_u16::base_decode_u16_6fadb::<
            { BitField_VariableLocation_0_4_u16::base_kMask_8f066 },
            { base_kShift_185f4 },
        >((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn set_mode(this: *mut Self, mode: VariableMode) {
        (*this).bit_field_ = BitField_VariableLocation_0_4_u16::update_u16_T::<
            { BitField_VariableLocation_0_4_u16::base_kMask_8f066 },
            { base_kShift_185f4 },
        >((*this).bit_field_, mode);
    }

    #[inline]
    pub unsafe fn set_is_static_flag(this: *mut Self, is_static_flag: IsStaticFlag) {
        (*this).bit_field_ = BitField_IsStaticFlag_14_1_u16::update_u16_T::<
            { BitField_IsStaticFlag_14_1_u16::base_kMask_1bbd5 },
            { base_kShift_af837 },
        >((*this).bit_field_, is_static_flag);
    }

    #[inline]
    pub unsafe fn is_static_flag(this: *const Self) -> IsStaticFlag {
        BitField_IsStaticFlag_14_1_u16::base_decode_u16_6fadb::<
            { BitField_IsStaticFlag_14_1_u16::base_kMask_1bbd5 },
            { base_kShift_af837 },
        >((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn is_static(this: *const Self) -> bool { Self::is_static_flag(this) == is_static_flag::kStatic }

    #[inline]
    pub unsafe fn has_forced_context_allocation(this: *const Self) -> bool {
        BitField_bool_10_1_u16::base_decode_u16_f6653::<{ BitField_bool_10_1_u16::base_kMask_67542 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn ForceContextAllocation(this: *mut Self) {
        (*this).bit_field_ = BitField_bool_10_1_u16::update_u16_bool::<
            { BitField_bool_10_1_u16::base_kMask_67542 },
            { base_kShift_f0bc7 },
        >((*this).bit_field_, true);
    }

    #[inline]
    pub unsafe fn is_used(this: *mut Self) -> bool {
        BitField_bool_11_1_u16::base_decode_u16_f6653::<{ BitField_bool_11_1_u16::base_kMask_73817 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn set_is_used(this: *mut Self) {
        (*this).bit_field_ = BitField_bool_11_1_u16::update_u16_bool::<
            { BitField_bool_11_1_u16::base_kMask_73817 },
            { base_kShift_59609 },
        >((*this).bit_field_, true);
    }

    #[inline]
    pub unsafe fn maybe_assigned(this: *const Self) -> MaybeAssignedFlag {
        BitField_MaybeAssignedFlag_13_1_u16::base_decode_u16_6fadb::<
            { BitField_MaybeAssignedFlag_13_1_u16::base_kMask_89f9a },
            { base_kShift_6949d },
        >((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn set_maybe_assigned(this: *mut Self) {
        (*this).bit_field_ = BitField_MaybeAssignedFlag_13_1_u16::update_u16_T::<
            { BitField_MaybeAssignedFlag_13_1_u16::base_kMask_89f9a },
            { base_kShift_6949d },
        >((*this).bit_field_, kMaybeAssigned);
    }

    #[inline]
    pub unsafe fn SetMaybeAssigned(this: *mut Self) {
        if IsImmutableLexicalVariableMode(Self::mode(this)) {
            return;
        }
        // Private names are only initialized once by us.
        if AstRawString::IsPrivateName((*this).name_) {
            return;
        }
        // If this variable is dynamically shadowing another variable, then that
        // variable could also be assigned (in the non-shadowing case).
        if Self::has_local_if_not_shadowed(this) {
            // Avoid repeatedly marking the same tree of variables by only recursing
            // when this variable's maybe_assigned status actually changes.
            if Self::maybe_assigned(this) == 0 {
                Self::SetMaybeAssigned(Self::local_if_not_shadowed(this));
            }
        }
        Self::set_maybe_assigned(this);
    }

    #[inline]
    pub unsafe fn initializer_position(this: *mut Self) -> i32 { (*this).initializer_position_ }

    #[inline]
    pub unsafe fn set_initializer_position(this: *mut Self, pos: i32) { (*this).initializer_position_ = pos; }

    #[inline]
    pub unsafe fn IsUnallocated(this: *const Self) -> bool { Self::location(this) == UNALLOCATED }

    #[inline]
    pub unsafe fn IsParameter(this: *const Self) -> bool { Self::location(this) == PARAMETER }

    #[inline]
    pub unsafe fn IsStackLocal(this: *const Self) -> bool { Self::location(this) == LOCAL }

    #[inline]
    pub unsafe fn IsStackAllocated(this: *const Self) -> bool { Self::IsParameter(this) || Self::IsStackLocal(this) }

    #[inline]
    pub unsafe fn IsContextSlot(this: *const Self) -> bool { Self::location(this) == CONTEXT }

    #[inline]
    pub unsafe fn IsLookupSlot(this: *const Self) -> bool { Self::location(this) == LOOKUP }

    #[inline]
    pub unsafe fn is_dynamic(this: *const Self) -> bool { IsDynamicVariableMode(Self::mode(this)) }

    /// Returns the InitializationFlag this Variable was created with.
    /// Scope analysis may allow us to relax this initialization
    /// requirement, which will be reflected in the return value of
    /// binding_needs_init().
    #[inline]
    pub unsafe fn initialization_flag(this: *const Self) -> InitializationFlag {
        BitField_InitializationFlag_12_1_u16::base_decode_u16_6fadb::<
            { BitField_InitializationFlag_12_1_u16::base_kMask_35833 },
            { base_kShift_46c08 },
        >((*this).bit_field_)
    }

    /// Whether this variable needs to be initialized with the hole at
    /// declaration time. Only returns valid results after scope analysis.
    #[inline]
    pub unsafe fn binding_needs_init(this: *const Self) -> bool {
        // Always initialize if hole initialization was forced during
        // scope analysis.
        if Self::IsHoleInitializationForced(this) {
            return true;
        }
        // If initialization was not forced, no need for initialization
        // for stack allocated variables, since UpdateNeedsHoleCheck()
        // in scopes.cc has proven that no VariableProxy refers to
        // this variable in such a way that a runtime hole check
        // would be generated.
        if Self::IsStackAllocated(this) {
            return false;
        }
        // Otherwise, defer to the flag set when this Variable was constructed.
        Self::initialization_flag(this) == kNeedsInitialization
    }
}

pub type Variable_HoleCheckState = u8;
pub mod variable_hole_check_state {
    pub const kUncached: u8 = 0;
    pub const kForce: u8 = 1;
    pub const kSkip: u8 = 2;
}

impl Variable {
    #[inline]
    pub unsafe fn hole_check_state(this: *const Self) -> Variable_HoleCheckState {
        BitField_HoleCheckState_10_2_u16::base_decode_u16_6fadb::<
            { BitField_HoleCheckState_10_2_u16::base_kMask_95c2a },
            { base_kShift_f0bc7 },
        >((*this).hole_check_analysis_bit_field_)
    }

    #[inline]
    pub unsafe fn set_hole_check_state(this: *mut Self, state: Variable_HoleCheckState) {
        (*this).hole_check_analysis_bit_field_ = BitField_HoleCheckState_10_2_u16::update_u16_T::<
            { BitField_HoleCheckState_10_2_u16::base_kMask_95c2a },
            { base_kShift_f0bc7 },
        >((*this).hole_check_analysis_bit_field_, state);
    }
}

pub type Variable_ForceHoleInitializationFlag = u32;
impl Variable {
    pub const kHoleInitializationNotForced: Variable_ForceHoleInitializationFlag = 0;
    pub const kHasHoleCheckUseInDifferentClosureScope: Variable_ForceHoleInitializationFlag = 1 << 0;
    pub const kHasHoleCheckUseInSameClosureScope: Variable_ForceHoleInitializationFlag = 1 << 1;
    pub const kHasHoleCheckUseInUnknownScope: Variable_ForceHoleInitializationFlag =
        Variable::kHasHoleCheckUseInDifferentClosureScope | Variable::kHasHoleCheckUseInSameClosureScope;

    #[inline]
    pub unsafe fn force_hole_initialization_flag_field(this: *const Self) -> Variable_ForceHoleInitializationFlag {
        BitField_dd00::base_decode_u16_46ec1((*this).hole_check_analysis_bit_field_)
    }

    #[inline]
    pub unsafe fn IsHoleInitializationForced(this: *const Self) -> bool {
        Self::force_hole_initialization_flag_field(this) != Self::kHoleInitializationNotForced
    }

    #[inline]
    pub unsafe fn HasHoleCheckUseInSameClosureScope(this: *const Self) -> bool {
        (Self::force_hole_initialization_flag_field(this) & Self::kHasHoleCheckUseInSameClosureScope) as i32 != 0
    }

    /// Called during scope analysis when a VariableProxy is found to
    /// reference this Variable in such a way that a hole check will
    /// be required at runtime.
    #[inline]
    pub unsafe fn ForceHoleInitialization(this: *mut Self, flag: Variable_ForceHoleInitializationFlag) {
        (*this).hole_check_analysis_bit_field_ |= BitField_dd00::encode_ForceHoleInitializationFlag(flag);
    }

    /// The 0th index is reserved for bindings for which the BytecodeGenerator
    /// should not elide hole checks, such as for bindings beyond the first N-1.
    ///
    /// This index in the bitmap must always be 0.
    pub const kUncacheableHoleCheckBitmapIndex: u8 = 0;

    pub const kHoleCheckBitmapBits: u8 = 64;

    #[inline]
    pub unsafe fn ResetHoleCheckBitmapIndex(this: *mut Self) {
        (*this).hole_check_analysis_bit_field_ =
            BitField_u8_0_8_u16::update_u16_T::<{ BitField_u8_0_8_u16::base_kMask_ca3d4 }, { base_kShift_185f4 }>(
                (*this).hole_check_analysis_bit_field_,
                Self::kUncacheableHoleCheckBitmapIndex,
            );
    }

    #[inline]
    pub unsafe fn RememberHoleCheckInBitmap(this: *mut Self, bitmap: *mut usize, list: *mut ZoneVector<*mut Self>) {
        let mut index = Self::HoleCheckBitmapIndex(this);
        if index == Self::kUncacheableHoleCheckBitmapIndex {
            index = ZoneVector::<*mut Self>::size(list).wrapping_add(1) as u8;
            // The bitmap is full.
            if index == Self::kHoleCheckBitmapBits {
                return;
            }
            Self::AssignHoleCheckBitmapIndex(this, list, index);
        }
        *bitmap |= 1usize.wrapping_shl(index as u32);
    }

    #[inline]
    pub unsafe fn HasRememberedHoleCheck(this: *const Self, bitmap: usize) -> bool {
        let index = Self::HoleCheckBitmapIndex(this);
        let result = (bitmap & 1usize.wrapping_shl(index as u32)) != 0;
        result
    }

    #[inline]
    pub unsafe fn throw_on_const_assignment(this: *const Self, language_mode: LanguageMode) -> bool {
        Self::kind(this) != SLOPPY_FUNCTION_NAME_VARIABLE || is_strict(language_mode)
    }

    #[inline]
    pub unsafe fn is_this(this: *const Self) -> bool { Self::kind(this) == THIS_VARIABLE }

    #[inline]
    pub unsafe fn is_parameter(this: *const Self) -> bool { Self::kind(this) == PARAMETER_VARIABLE }

    #[inline]
    pub unsafe fn is_sloppy_block_function(this: *mut Self) -> bool {
        Self::kind(this) == SLOPPY_BLOCK_FUNCTION_VARIABLE
    }

    #[inline]
    pub unsafe fn local_if_not_shadowed(this: *const Self) -> *mut Self { (*this).local_if_not_shadowed_ }

    #[inline]
    pub unsafe fn has_local_if_not_shadowed(this: *const Self) -> bool { !(*this).local_if_not_shadowed_.is_null() }

    #[inline]
    pub unsafe fn set_local_if_not_shadowed(this: *mut Self, local: *mut Self) {
        (*this).local_if_not_shadowed_ = local;
    }

    #[inline]
    pub unsafe fn location(this: *const Self) -> VariableLocation {
        BitField_VariableLocation_7_3_u16::base_decode_u16_6fadb::<
            { BitField_VariableLocation_7_3_u16::base_kMask_abdd2 },
            { base_kShift_0b8df },
        >((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> VariableKind {
        BitField_VariableKind_4_3_u16::base_decode_u16_6fadb::<
            { BitField_VariableKind_4_3_u16::base_kMask_111ad },
            { base_kShift_148a0 },
        >((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }

    /// LINT.IfChange(VariableIsReceiver)
    #[inline]
    pub unsafe fn IsReceiver(this: *const Self) -> bool { (*this).index_ == -1 }

    // LINT.ThenChange(/src/debug/debug-scope-info.cc:VariableIsReceiver)

    /// LINT.IfChange(VariableIsExport)
    #[inline]
    pub unsafe fn IsExport(this: *const Self) -> bool { Self::index(this) > 0 }

    // LINT.ThenChange(/src/debug/debug-scope-info.h:VariableIsExport)

    #[inline]
    pub unsafe fn AllocateTo(this: *mut Self, location: VariableLocation, index: i32) {
        (*this).bit_field_ = BitField_VariableLocation_7_3_u16::update_u16_T::<
            { BitField_VariableLocation_7_3_u16::base_kMask_abdd2 },
            { base_kShift_0b8df },
        >((*this).bit_field_, location);
        (*this).index_ = index;
    }

    #[inline]
    pub unsafe fn MakeParameterNonSimple(this: *mut Self) {
        (*this).bit_field_ = BitField_VariableLocation_0_4_u16::update_u16_T::<
            { BitField_VariableLocation_0_4_u16::base_kMask_8f066 },
            { base_kShift_185f4 },
        >((*this).bit_field_, variable_mode::kLet);
        (*this).bit_field_ = BitField_InitializationFlag_12_1_u16::update_u16_T::<
            { BitField_InitializationFlag_12_1_u16::base_kMask_35833 },
            { base_kShift_46c08 },
        >((*this).bit_field_, kNeedsInitialization);
        // It's possible a parameter hasn't been used but when we introduce
        // temporaries, it will be used in the initialization block.
        Self::set_is_used(this);
    }

    #[inline]
    pub unsafe fn DefaultInitializationFlag(mode: VariableMode) -> InitializationFlag {
        if mode == variable_mode::kVar { kCreatedInitialized } else { kNeedsInitialization }
    }

    #[inline]
    pub unsafe fn HoleCheckBitmapIndex(this: *const Self) -> u8 {
        BitField_u8_0_8_u16::base_decode_u16_6fadb::<{ BitField_u8_0_8_u16::base_kMask_ca3d4 }, { base_kShift_185f4 }>(
            (*this).hole_check_analysis_bit_field_,
        )
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}
