// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/variables.cc, src/ast/variables.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::Scope;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_7, BitField};
use crate::src::common::globals::{
    InitializationFlag, IsStaticFlag, LanguageMode, MaybeAssignedFlag, NO_SOURCE_POSITION, VariableKind,
    VariableLocation, VariableMode, is_dynamic_variable_mode, is_immutable_lexical_variable_mode, is_strict,
};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::string::InternalizedString;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::is_declared_variable_mode,
    src::common::globals::is_immutable_lexical_or_private_variable_mode,
    src::common::globals::is_lexical_variable_mode, src::common::globals::is_private_method_or_accessor_variable_mode,
};

/// The AST refers to variables via VariableProxies - placeholders for the actual
/// variables. Variables themselves are never directly referred to from the AST,
/// they are maintained by scopes, and referred to from VariableProxies and Slots
/// after binding and variable allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub scope: Ptr<Scope>,
    pub name: Ptr<AstRawString>,
    /// If this field is set, this variable references the stored locally bound
    /// variable, but it might be shadowed by variable bindings introduced by with
    /// blocks or sloppy 'eval' calls between the reference scope (inclusive) and
    /// the binding scope (exclusive).
    pub local_if_not_shadowed: Ptr<Variable>,
    pub next: Ptr<Variable>,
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
        scope: Ptr<Scope>,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        kind: VariableKind,
        initialization_flag: InitializationFlag,
        maybe_assigned_flag: MaybeAssignedFlag,
        is_static_flag: IsStaticFlag,
    ) -> Self {
        // Var declared variables never need initialization.
        rt::dcheck!(
            !(matches!(mode, VariableMode::Var)
                && matches!(initialization_flag, InitializationFlag::NeedsInitialization))
        );
        rt::dcheck!(
            !matches!(mode, VariableMode::Const) || matches!(maybe_assigned_flag, MaybeAssignedFlag::NotAssigned)
        );
        rt::dcheck!(
            !matches!(is_static_flag, IsStaticFlag::Static) || is_immutable_lexical_or_private_variable_mode(mode)
        );
        Self {
            scope,
            name,
            local_if_not_shadowed: Ptr::null(),
            next: Ptr::null(),
            index: -1,
            initializer_position: NO_SOURCE_POSITION,
            bit_field: BitField::<MaybeAssignedFlag, 13, 1, u16>::encode(maybe_assigned_flag)
                | BitField::<InitializationFlag, 12, 1, u16>::encode(initialization_flag)
                | BitField::<VariableMode, 0, 4, u16>::encode::<{ BIT_FIELD_SHIFT_0 }>(mode)
                | BitField::<bool, 11, 1, u16>::encode::<{ BIT_FIELD_SHIFT_11 }>(false)
                | BitField::<bool, 10, 1, u16>::encode::<{ BIT_FIELD_SHIFT_10 }>(false)
                | BitField::<VariableLocation, 7, 3, u16>::encode::<{ BIT_FIELD_SHIFT_7 }>(
                    VariableLocation::UNALLOCATED,
                )
                | BitField::<VariableKind, 4, 3, u16>::encode(kind)
                | BitField::<IsStaticFlag, 14, 1, u16>::encode(is_static_flag),
            hole_check_analysis_bit_field: BitField::<u8, 0, 8, u16>::encode(Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX)
                | BitField::<ForceHoleInitializationFlag, 8, 2, u16>::encode(
                    ForceHoleInitializationFlag::HoleInitializationNotForced,
                ),
        }
    }

    /// The source code for an eval() call may refer to a variable that is
    /// in an outer scope about which we don't know anything (it may not
    /// be the script scope). scope() is nullptr in that case. Currently the
    /// scope is only used to follow the context chain length.
    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.scope }

    /// This is for adjusting the scope of temporaries used when desugaring
    /// parameter initializers.
    #[inline]
    pub unsafe fn set_scope(&self, scope: Ptr<Scope>) { self.m().scope = scope; }

    #[inline]
    pub unsafe fn name(&self) -> Handle_2<InternalizedString> { self.name.string() }

    #[inline]
    pub unsafe fn raw_name(&self) -> Ptr<AstRawString> { self.name }

    #[inline]
    pub unsafe fn mode(&self) -> VariableMode {
        BitField::<VariableMode, 0, 4, u16>::decode::<
            { BitField::<VariableMode, 0, 4, u16>::MASK_VARIABLE_MODE },
            { BIT_FIELD_SHIFT_0 },
        >(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_mode(&self, mode: VariableMode) {
        self.m().bit_field = BitField::<VariableMode, 0, 4, u16>::update::<
            { BitField::<VariableMode, 0, 4, u16>::MASK_VARIABLE_MODE },
            { BIT_FIELD_SHIFT_0 },
        >(self.bit_field, mode);
    }

    #[inline]
    pub unsafe fn set_is_static_flag(&self, is_static_flag: IsStaticFlag) {
        self.m().bit_field = BitField::<IsStaticFlag, 14, 1, u16>::update::<
            { BitField::<IsStaticFlag, 14, 1, u16>::MASK_IS_STATIC_FLAG },
            0,
        >(self.bit_field, is_static_flag);
    }

    #[inline]
    pub unsafe fn is_static_flag(&self) -> IsStaticFlag { BitField::<IsStaticFlag, 14, 1, u16>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn is_static(&self) -> bool { matches!(self.is_static_flag(), IsStaticFlag::Static) }

    #[inline]
    pub unsafe fn has_forced_context_allocation(&self) -> bool {
        BitField::<bool, 10, 1, u16>::decode::<{ BitField::<bool, 10, 1, u16>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn force_context_allocation(&self) {
        rt::dcheck!(
            self.is_unallocated()
                || self.is_context_slot()
                || self.is_lookup_slot()
                || matches!(self.location(), VariableLocation::MODULE)
        );
        self.m().bit_field = BitField::<bool, 10, 1, u16>::update::<
            { BitField::<bool, 10, 1, u16>::MASK_BOOL },
            { BIT_FIELD_SHIFT_10 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn is_used(&self) -> bool {
        BitField::<bool, 11, 1, u16>::decode::<{ BitField::<bool, 11, 1, u16>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_used(&self) {
        self.m().bit_field = BitField::<bool, 11, 1, u16>::update::<
            { BitField::<bool, 11, 1, u16>::MASK_BOOL },
            { BIT_FIELD_SHIFT_11 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn maybe_assigned(&self) -> MaybeAssignedFlag {
        BitField::<MaybeAssignedFlag, 13, 1, u16>::decode(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_maybe_assigned(&self) {
        self.m().bit_field = BitField::<MaybeAssignedFlag, 13, 1, u16>::update::<
            { BitField::<MaybeAssignedFlag, 13, 1, u16>::MASK_MAYBE_ASSIGNED_FLAG },
            0,
        >(self.bit_field, MaybeAssignedFlag::MaybeAssigned);
    }

    #[inline]
    pub unsafe fn set_maybe_assigned_2(&self) {
        if is_immutable_lexical_variable_mode(self.mode()) {
            return;
        }
        // Private names are only initialized once by us.
        if self.name.is_private_name() {
            return;
        }
        // If this variable is dynamically shadowing another variable, then that
        // variable could also be assigned (in the non-shadowing case).
        if self.has_local_if_not_shadowed() {
            // Avoid repeatedly marking the same tree of variables by only recursing
            // when this variable's maybe_assigned status actually changes.
            if matches!(self.maybe_assigned(), MaybeAssignedFlag::NotAssigned) {
                self.local_if_not_shadowed().set_maybe_assigned_2();
            }
            rt::dcheck!(
                !!is_immutable_lexical_variable_mode(self.local_if_not_shadowed().mode())
                    || !matches!(self.local_if_not_shadowed().maybe_assigned(), MaybeAssignedFlag::NotAssigned)
            );
        }
        self.set_maybe_assigned();
    }

    #[inline]
    pub unsafe fn initializer_position(&self) -> i32 { self.initializer_position }

    #[inline]
    pub unsafe fn set_initializer_position(&self, pos: i32) { self.m().initializer_position = pos; }

    #[inline]
    pub unsafe fn is_unallocated(&self) -> bool { matches!(self.location(), VariableLocation::UNALLOCATED) }

    #[inline]
    pub unsafe fn is_parameter(&self) -> bool { matches!(self.location(), VariableLocation::PARAMETER) }

    #[inline]
    pub unsafe fn is_stack_local(&self) -> bool { matches!(self.location(), VariableLocation::LOCAL) }

    #[inline]
    pub unsafe fn is_stack_allocated(&self) -> bool { self.is_parameter() || self.is_stack_local() }

    #[inline]
    pub unsafe fn is_context_slot(&self) -> bool { matches!(self.location(), VariableLocation::CONTEXT) }

    #[inline]
    pub unsafe fn is_lookup_slot(&self) -> bool { matches!(self.location(), VariableLocation::LOOKUP) }

    #[inline]
    pub unsafe fn is_dynamic(&self) -> bool { is_dynamic_variable_mode(self.mode()) }

    /// Returns the InitializationFlag this Variable was created with.
    /// Scope analysis may allow us to relax this initialization
    /// requirement, which will be reflected in the return value of
    /// binding_needs_init().
    #[inline]
    pub unsafe fn initialization_flag(&self) -> InitializationFlag {
        BitField::<InitializationFlag, 12, 1, u16>::decode(self.bit_field)
    }

    /// Whether this variable needs to be initialized with the hole at
    /// declaration time. Only returns valid results after scope analysis.
    #[inline]
    pub unsafe fn binding_needs_init(&self) -> bool {
        rt::dcheck!(
            !matches!(self.initialization_flag(), InitializationFlag::NeedsInitialization)
                || (is_lexical_variable_mode(self.mode()) || is_private_method_or_accessor_variable_mode(self.mode()))
        );
        rt::dcheck!(
            !self.is_hole_initialization_forced()
                || matches!(self.initialization_flag(), InitializationFlag::NeedsInitialization)
        );
        // Always initialize if hole initialization was forced during
        // scope analysis.
        if self.is_hole_initialization_forced() {
            return true;
        }
        // If initialization was not forced, no need for initialization
        // for stack allocated variables, since update_needs_hole_check()
        // in scopes.cc has proven that no VariableProxy refers to
        // this variable in such a way that a runtime hole check
        // would be generated.
        if self.is_stack_allocated() {
            return false;
        }
        // Otherwise, defer to the flag set when this Variable was constructed.
        matches!(self.initialization_flag(), InitializationFlag::NeedsInitialization)
    }
}

impl HoleCheckState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Skip as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Variable {
    #[inline]
    pub unsafe fn hole_check_state(&self) -> HoleCheckState {
        BitField::<HoleCheckState, 10, 2, u16>::decode(self.hole_check_analysis_bit_field)
    }

    #[inline]
    pub unsafe fn set_hole_check_state(&self, state: HoleCheckState) {
        self.m().hole_check_analysis_bit_field = BitField::<HoleCheckState, 10, 2, u16>::update::<
            { BitField::<HoleCheckState, 10, 2, u16>::MASK_HOLE_CHECK_STATE },
            0,
        >(self.hole_check_analysis_bit_field, state);
    }
}

impl ForceHoleInitializationFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::HasHoleCheckUseInUnknownScope as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Variable {
    #[inline]
    pub unsafe fn force_hole_initialization_flag_field(&self) -> ForceHoleInitializationFlag {
        BitField::<ForceHoleInitializationFlag, 8, 2, u16>::decode(self.hole_check_analysis_bit_field)
    }

    #[inline]
    pub unsafe fn is_hole_initialization_forced(&self) -> bool {
        !matches!(self.force_hole_initialization_flag_field(), ForceHoleInitializationFlag::HoleInitializationNotForced)
    }

    #[inline]
    pub unsafe fn has_hole_check_use_in_same_closure_scope(&self) -> bool {
        (self.force_hole_initialization_flag_field() as i32
            & ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope as i32)
            != 0
    }

    /// Called during scope analysis when a VariableProxy is found to
    /// reference this Variable in such a way that a hole check will
    /// be required at runtime.
    #[inline]
    pub unsafe fn force_hole_initialization(&self, flag: ForceHoleInitializationFlag) {
        rt::dcheck!(matches!(self.initialization_flag(), InitializationFlag::NeedsInitialization));
        rt::dcheck!(!matches!(flag, ForceHoleInitializationFlag::HoleInitializationNotForced));
        rt::dcheck!(is_lexical_variable_mode(self.mode()) || is_private_method_or_accessor_variable_mode(self.mode()));
        self.m().hole_check_analysis_bit_field |= BitField::<ForceHoleInitializationFlag, 8, 2, u16>::encode(flag);
    }

    /// The 0th index is reserved for bindings for which the BytecodeGenerator
    /// should not elide hole checks, such as for bindings beyond the first N-1.
    ///
    /// This index in the bitmap must always be 0.
    pub const UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX: u8 = 0;

    pub const HOLE_CHECK_BITMAP_BITS: u8 = 64;

    #[inline]
    pub unsafe fn reset_hole_check_bitmap_index(&self) {
        self.m().hole_check_analysis_bit_field =
            BitField::<u8, 0, 8, u16>::update::<{ BitField::<u8, 0, 8, u16>::MASK_U8 }, 0>(
                self.hole_check_analysis_bit_field,
                Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX,
            );
    }

    #[inline]
    pub unsafe fn remember_hole_check_in_bitmap(&self, bitmap: Ptr<usize>, list: Ptr<ZoneVector<Ptr<Self>>>) {
        // DCHECK(v8_flags.ignition_elide_redundant_tdz_checks);
        let mut index = self.hole_check_bitmap_index();
        if index == Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX {
            index = list.size().wrapping_add(1) as u8;
            // The bitmap is full.
            if index == Self::HOLE_CHECK_BITMAP_BITS {
                return;
            }
            self.assign_hole_check_bitmap_index(list, index);
        }
        *bitmap.m() |= 1usize.wrapping_shl(index as u32);
        rt::dcheck!(0 == (*bitmap & (1 << Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX as i32)));
    }

    #[inline]
    pub unsafe fn has_remembered_hole_check(&self, bitmap: usize) -> bool {
        let index = self.hole_check_bitmap_index();
        let result = (bitmap & 1usize.wrapping_shl(index as u32)) != 0;
        rt::dcheck!(!(index == Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX) || !result);
        result
    }

    #[inline]
    pub unsafe fn throw_on_const_assignment(&self, language_mode: LanguageMode) -> bool {
        !matches!(self.kind(), VariableKind::SLOPPY_FUNCTION_NAME_VARIABLE) || is_strict(language_mode)
    }

    #[inline]
    pub unsafe fn is_this(&self) -> bool { matches!(self.kind(), VariableKind::THIS_VARIABLE) }

    #[inline]
    pub unsafe fn is_parameter_2(&self) -> bool { matches!(self.kind(), VariableKind::PARAMETER_VARIABLE) }

    #[inline]
    pub unsafe fn is_sloppy_block_function(&self) -> bool {
        matches!(self.kind(), VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE)
    }

    #[inline]
    // DCHECK((mode() == VariableMode::DynamicLocal || mode() == VariableMode::Dynamic) &&
    //     has_local_if_not_shadowed());
    pub unsafe fn local_if_not_shadowed(&self) -> Ptr<Self> { self.local_if_not_shadowed }

    #[inline]
    pub unsafe fn has_local_if_not_shadowed(&self) -> bool { !self.local_if_not_shadowed.is_null() }

    #[inline]
    pub unsafe fn set_local_if_not_shadowed(&self, local: Ptr<Self>) { self.m().local_if_not_shadowed = local; }

    #[inline]
    pub unsafe fn location(&self) -> VariableLocation {
        BitField::<VariableLocation, 7, 3, u16>::decode::<
            { BitField::<VariableLocation, 7, 3, u16>::MASK_VARIABLE_LOCATION },
            { BIT_FIELD_SHIFT_7 },
        >(self.bit_field)
    }

    #[inline]
    pub unsafe fn kind(&self) -> VariableKind { BitField::<VariableKind, 4, 3, u16>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }

    /// LINT.IfChange(VariableIsReceiver)
    #[inline]
    // DCHECK(is_parameter());
    pub unsafe fn is_receiver(&self) -> bool { self.index == -1 }

    // LINT.ThenChange(/src/debug/debug-scope-info.cc:VariableIsReceiver)

    /// LINT.IfChange(VariableIsExport)
    #[inline]
    // DCHECK_EQ(location(), VariableLocation::MODULE);
    // DCHECK_NE(index(), 0);
    pub unsafe fn is_export(&self) -> bool { self.index() > 0 }

    // LINT.ThenChange(/src/debug/debug-scope-info.h:VariableIsExport)

    #[inline]
    pub unsafe fn allocate_to(&self, location: VariableLocation, index: i32) {
        rt::dcheck!(self.is_unallocated() || (self.location() == location && self.index() == index));
        rt::dcheck!(!matches!(location, VariableLocation::MODULE) || index != 0);
        self.m().bit_field = BitField::<VariableLocation, 7, 3, u16>::update::<
            { BitField::<VariableLocation, 7, 3, u16>::MASK_VARIABLE_LOCATION },
            { BIT_FIELD_SHIFT_7 },
        >(self.bit_field, location);
        rt::dcheck!(location == self.location());
        self.m().index = index;
    }

    #[inline]
    pub unsafe fn make_parameter_non_simple(&self) {
        rt::dcheck!(self.is_parameter_2());
        self.m().bit_field = BitField::<VariableMode, 0, 4, u16>::update::<
            { BitField::<VariableMode, 0, 4, u16>::MASK_VARIABLE_MODE },
            { BIT_FIELD_SHIFT_0 },
        >(self.bit_field, VariableMode::Let);
        self.m().bit_field = BitField::<InitializationFlag, 12, 1, u16>::update::<
            { BitField::<InitializationFlag, 12, 1, u16>::MASK_INITIALIZATION_FLAG },
            0,
        >(self.bit_field, InitializationFlag::NeedsInitialization);
        // It's possible a parameter hasn't been used but when we introduce
        // temporaries, it will be used in the initialization block.
        self.set_is_used();
    }

    #[inline]
    pub unsafe fn default_initialization_flag(mode: VariableMode) -> InitializationFlag {
        rt::dcheck!(is_declared_variable_mode(mode));
        if matches!(mode, VariableMode::Var) {
            InitializationFlag::CreatedInitialized
        } else {
            InitializationFlag::NeedsInitialization
        }
    }

    #[inline]
    pub unsafe fn hole_check_bitmap_index(&self) -> u8 {
        BitField::<u8, 0, 8, u16>::decode(self.hole_check_analysis_bit_field)
    }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }

    // ----------------------------------------------------------------------------
    // Implementation Variable.

    pub unsafe fn construct(&self, other: Ptr<Self>) {
        self.m().scope = other.scope;
        self.m().name = other.name;
        self.m().local_if_not_shadowed = Ptr::null();
        self.m().next = Ptr::null();
        self.m().index = other.index;
        self.m().initializer_position = other.initializer_position;
        self.m().bit_field = other.bit_field;
    }

    pub unsafe fn is_global_object_property(&self) -> bool {
        // Temporaries are never global, they must always be allocated in the
        // activation frame.
        (is_dynamic_variable_mode(self.mode()) || matches!(self.mode(), VariableMode::Var))
            && !self.scope.is_null()
            && self.scope.is_script_scope()
    }

    /// True for 'let' and 'const' variables declared in the script scope of a REPL
    /// script.
    pub unsafe fn is_repl_global(&self) -> bool {
        self.scope().is_repl_mode_scope()
            && (matches!(self.mode(), VariableMode::Let)
                || matches!(self.mode(), VariableMode::Const)
                || matches!(self.mode(), VariableMode::Using)
                || matches!(self.mode(), VariableMode::AwaitUsing))
    }

    /// Rewrites the VariableLocation of repl script scope 'lets' to REPL_GLOBAL.
    pub unsafe fn rewrite_location_for_repl(&self) {
        rt::dcheck!(self.scope.is_repl_mode_scope());
        if matches!(self.mode(), VariableMode::Let)
            || matches!(self.mode(), VariableMode::Const)
            || matches!(self.mode(), VariableMode::Using)
            || matches!(self.mode(), VariableMode::AwaitUsing)
        {
            rt::dcheck!(matches!(self.location(), VariableLocation::CONTEXT));
            self.m().bit_field = BitField::<VariableLocation, 7, 3, u16>::update::<
                { BitField::<VariableLocation, 7, 3, u16>::MASK_VARIABLE_LOCATION },
                { BIT_FIELD_SHIFT_7 },
            >(self.bit_field, VariableLocation::REPL_GLOBAL);
        }
    }

    pub unsafe fn assign_hole_check_bitmap_index(&self, list: Ptr<ZoneVector<Ptr<Self>>>, next_index: u8) {
        // DCHECK_EQ(next_index, list.size() + 1);
        rt::dcheck!(Self::UNCACHEABLE_HOLE_CHECK_BITMAP_INDEX != next_index);
        rt::dcheck!(next_index < Self::HOLE_CHECK_BITMAP_BITS);
        self.m().hole_check_analysis_bit_field = BitField::<u8, 0, 8, u16>::update::<
            { BitField::<u8, 0, 8, u16>::MASK_U8 },
            0,
        >(self.hole_check_analysis_bit_field, next_index);
        list.push_back(Ptr::to(&mut { self.p() }));
    }
}
