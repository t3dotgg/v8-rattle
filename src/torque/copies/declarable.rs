// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarable.h

use std::marker::PhantomData;
use crate::lib::optional::OptionalTypeConstraint;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapCallable, UnorderedMapType};
use crate::lib::vector::GenericParameters;
use crate::src::torque::ast::{CallableDeclaration, GenericCallableDeclaration, GenericTypeDeclaration, TypeDeclaration};
use crate::src::torque::declarable::{
    Callable, DECLARABLE_TYPE_INFO, Declarable, DeclarableKind, GenericDeclarable, GenericDeclarableVtable,
};
use crate::src::torque::types::Type;

impl GenericDeclarable<*const Type, *mut GenericTypeDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(GENERIC_DECLARABLE_TYPE_VTABLE);
        OptionalTypeConstraint::destroy_3(&raw mut (*this).constraints);
        UnorderedMapType::destroy_7(&raw mut (*this).specializations);
        string::destroy(&raw mut (*this).name);
        Declarable::destroy(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn declaration(this: *const Self) -> *mut TypeDeclaration { (*(*this).generic_declaration).declaration }

    #[inline]
    pub unsafe fn generic_parameters(this: *const Self) -> *const GenericParameters {
        &raw const (*(*this).generic_declaration).generic_parameters
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        name: *const string,
        generic_declaration: *mut GenericTypeDeclaration,
    ) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = rt::table!(GENERIC_DECLARABLE_TYPE_VTABLE);
        (*this).name = string::new_copy(name);

        (*this).generic_declaration = generic_declaration;
        (*this).specializations = UnorderedMapType::new();

        (*this).constraints = OptionalTypeConstraint::new();
        // DCHECK(!generic_declaration->generic_parameters.empty());
    }
}

impl GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(GENERIC_DECLARABLE_CALLABLE_VTABLE);
        OptionalTypeConstraint::destroy_3(&raw mut (*this).constraints);
        UnorderedMapCallable::destroy_7(&raw mut (*this).specializations);
        string::destroy(&raw mut (*this).name);
        Declarable::destroy(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name }

    #[inline]
    pub unsafe fn declaration(this: *const Self) -> *mut CallableDeclaration {
        (*(*this).generic_declaration).declaration
    }

    #[inline]
    pub unsafe fn generic_parameters(this: *const Self) -> *const GenericParameters {
        &raw const (*(*this).generic_declaration).generic_parameters
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        name: *const string,
        generic_declaration: *mut GenericCallableDeclaration,
    ) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = rt::table!(GENERIC_DECLARABLE_CALLABLE_VTABLE);
        (*this).name = string::new_copy(name);

        (*this).generic_declaration = generic_declaration;
        (*this).specializations = UnorderedMapCallable::new();

        (*this).constraints = OptionalTypeConstraint::new();
        // DCHECK(!generic_declaration->generic_parameters.empty());
    }
}

pub static GENERIC_DECLARABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17GenericDeclarableIPKNS1_4TypeEPNS1_22GenericTypeDeclarationEEE",
        DECLARABLE_TYPE_INFO.p(),
    ));

pub static GENERIC_DECLARABLE_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17GenericDeclarableIPNS1_8CallableEPNS1_26GenericCallableDeclarationEEE",
        DECLARABLE_TYPE_INFO.p(),
    ));

impl rt::Destroy for GenericDeclarable<*const Type, *mut GenericTypeDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarable<*const Type, *mut GenericTypeDeclaration>) {
        GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::destroy(this)
    }
}

pub static GENERIC_DECLARABLE_TYPE_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_DECLARABLE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration> {
        destroy: GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::destroy,
        delete: |p0| unsafe {
            GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: |p0| unsafe { Declarable::type_name(p0 as *const Declarable) },
        _of: PhantomData,
    },
},));

impl rt::Destroy for GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>) {
        GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::destroy(this)
    }
}

pub static GENERIC_DECLARABLE_CALLABLE_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_DECLARABLE_2_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration> {
        destroy: GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::destroy,
        delete: |p0| unsafe {
            GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: |p0| unsafe { Declarable::type_name(p0 as *const Declarable) },
        _of: PhantomData,
    },
},));
