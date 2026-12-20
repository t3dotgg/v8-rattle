// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::lib::__optional::optional::__Cr_optional_695cf;
#[cfg(feature = "torque_base")]
use crate::lib::__optional::optional::__optional_move_base_VisitResult_0;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, CurrentScope, Scope};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{
    BindingsManager, ImplementationVisitor_CurrentCallable, ImplementationVisitor_CurrentReturnValue,
    ImplementationVisitor_LabelBindingsManager, ImplementationVisitor_ValueBindingsManager, LocalLabel, LocalValue,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{CurrentSourceFile, CurrentSourcePosition, SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::VisitResult;

/// {ContextualVariable} provides a clean alternative to a global variable.
/// The contextual variable is mutable, and supports managing the value of
/// a variable in a well-nested fashion via the {Scope} class.
/// {ContextualVariable} only stores a pointer to the current value, which
/// is stored in a {Scope} object. The most recent value can be retrieved
/// via Get(). Because only {Scope} has actual storage, there must be at
/// least one active {Scope} (i.e. in a surrounding C++ scope), whenever Get()
/// is called.
/// Note that contextual variables must only be used from the same thread,
/// i.e. {Scope} and Get() have to be in the same thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable<Derived, VarType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Derived, VarType)>,
}

#[cfg(feature = "torque_base")]
pub type ContextualVariable_6175 = ContextualVariable<
    ImplementationVisitor_CurrentReturnValue,
    __Cr_optional_695cf<VisitResult, __optional_move_base_VisitResult_0>,
>;

#[cfg(feature = "torque_base")]
pub type ContextualVariable_b6f4 =
    ContextualVariable<ImplementationVisitor_LabelBindingsManager, BindingsManager<LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariable_6d75 =
    ContextualVariable<ImplementationVisitor_ValueBindingsManager, BindingsManager<LocalValue>>;

/// A {Scope} contains a new object of type {VarType} and gives
/// ContextualVariable::Get() access to it. Upon destruction, the contextual
/// variable is restored to the state before the {Scope} was created. Scopes
/// have to follow a stack discipline:  A {Scope} has to be destructed before
/// any older scope is destructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_Scope<Derived, VarType> {
    pub value_: VarType,
    pub previous_: *mut ContextualVariable_Scope<Derived, VarType>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(feature = "torque_base")]
pub type ContextualVariable_6175_Scope = ContextualVariable_Scope<
    ImplementationVisitor_CurrentReturnValue,
    __Cr_optional_695cf<VisitResult, __optional_move_base_VisitResult_0>,
>;

#[cfg(feature = "torque_base")]
pub type ContextualVariable_b6f4_Scope =
    ContextualVariable_Scope<ImplementationVisitor_LabelBindingsManager, BindingsManager<LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariable_6d75_Scope =
    ContextualVariable_Scope<ImplementationVisitor_ValueBindingsManager, BindingsManager<LocalValue>>;

#[cfg(feature = "torque_base")]
impl ContextualVariable_Scope<CurrentScope, *mut Scope> {
    #[inline]
    pub unsafe fn base_ctor_T_39_a03a3<T: Copy>(this: *mut Self, args: *mut T) {
        (*this).value_ = args as *mut Scope;
        (*this).previous_ = *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e();
        *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e() = this;
    }

    #[inline]
    pub unsafe fn ctor_Scope_ptr_ref(this: *mut Self, args: *mut Scope) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e();
        *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e() = this;
    }
}

#[cfg(feature = "torque_base")]
impl ContextualVariable_Scope<CurrentSourceFile, SourceId> {
    #[inline]
    pub unsafe fn ctor_SourceId_ref(this: *mut Self, args: SourceId) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable::<CurrentSourceFile, SourceId>::base_Top_b37e2();
        *ContextualVariable::<CurrentSourceFile, SourceId>::base_Top_b37e2() = this;
    }
}

#[cfg(feature = "torque_base")]
impl ContextualVariable_Scope<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn ctor_SourcePosition_ref_39(this: *mut Self, args: *mut SourcePosition) {
        (*this).value_ = *args;
        (*this).previous_ = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Top_72479();
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Top_72479() = this;
    }
}

#[cfg(feature = "torque_base")]
impl ContextualVariable_Scope<ImplementationVisitor_CurrentCallable, *mut Callable> {
    #[inline]
    pub unsafe fn base_ctor_T_39_7c7e5<T: Copy>(this: *mut Self, args: *mut T) {
        (*this).value_ = args as *mut Callable;
        (*this).previous_ =
            *ContextualVariable::<ImplementationVisitor_CurrentCallable, *mut Callable>::base_Top_9d480();
        *ContextualVariable::<ImplementationVisitor_CurrentCallable, *mut Callable>::base_Top_9d480() = this;
    }
}

impl<Derived: Copy, VarType: Copy> ContextualVariable_Scope<Derived, VarType> {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut VarType { &raw mut (*this).value_ }
}
