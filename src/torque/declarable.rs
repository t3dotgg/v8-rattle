// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarable.cc, src/torque/declarable.h

use std::marker::PhantomData;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, __hash_node_destructor};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::optional::{
    MaybeSpecializationKey, NULLOPT, OptionalStringBasicString, OptionalTypeConstraint, OptionalVisitResult, optional_2,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str_copy, add_string, add_string_string_copy, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{
    UnorderedMapCallable, UnorderedMapDeclarable, UnorderedMapType, __hash_map_const_iterator, eq_hash_const_iterator,
    unordered_map,
};
use crate::lib::utility::pair;
use crate::lib::vector::{NameVector, TypeVector, VectorTypePtr, vector};
use crate::opaque::__hash_value_type;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashing::hash;
use crate::src::maglev::maglev_kna_map::New;
use crate::src::torque::ast::{
    CallableDeclaration, Expression, GenericCallableDeclaration, GenericParameter, GenericTypeDeclaration, Identifier,
    Statement, TorqueBuiltinDeclaration, TorqueMacroDeclaration, TypeDeclaration,
};
use crate::src::torque::declarations::DynamicCast;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AggregateType, Signature, TopType, Type, VisitResult, print_parameter_types, print_type, print_type_vector,
};
use crate::src::torque::utils::{
    MessageBuilder, OpShl, TEST_NAMESPACE_NAME, error_with_arg, print_comma_separated_list_with_transform,
    report_error_4, report_error_with_arg, to_string_type_type_type,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QualifiedName {
    pub namespace_qualification: vector<string, allocator<string>>,
    pub name: string,
}

impl QualifiedName {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.name.destroy();
        self.namespace_qualification.destroy_4();
    }

    #[inline]
    pub unsafe fn with_namespace_qualification(
        namespace_qualification: Ptr<vector<string, allocator<string>>>,
        name: Ptr<string>,
    ) -> Self {
        Self { namespace_qualification: vector::new_move(namespace_qualification), name: string::new_move(name) }
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>) -> Self {
        Self::with_namespace_qualification(
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            Ptr::to(&mut rt::scoped(string::new_move(name)).0),
        )
    }

    #[inline]
    pub unsafe fn has_namespace_qualification(&self) -> bool { !self.namespace_qualification.empty() }

    #[inline]
    pub unsafe fn drop_first_namespace_qualification(&self, ret: Ptr<Self>) {
        *ret.m() = {
            Self::with_namespace_qualification(
                Ptr::to(
                    &mut rt::scoped(vector::<string, allocator<string>>::with_first_first_string(
                        self.namespace_qualification.begin().add(1),
                        self.namespace_qualification.end(),
                    ))
                    .0,
                ),
                Ptr::to(&mut rt::scoped(string::new_copy(self.name.p())).0),
            )
        };
    }
}

impl rt::Destroy for QualifiedName {
    #[inline(always)]
    unsafe fn destroy(this: *mut QualifiedName) { QualifiedName::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declarable {
    pub vptr: Ptr<rt::Table>,
    pub kind: DeclarableKind,
    pub parent_scope: Ptr<Scope>,
    pub position: SourcePosition,
    pub identifier_position: SourcePosition,
    pub is_user_defined: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeclarableKind {
    Namespace,
    TorqueMacro,
    ExternMacro,
    Method,
    Builtin,
    RuntimeFunction,
    Intrinsic,
    GenericCallable,
    GenericType,
    TypeAlias,
    ExternConstant,
    NamespaceConstant,
}

impl Declarable {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeclarableVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn kind(&self) -> DeclarableKind { self.kind }

    #[inline]
    pub unsafe fn is_namespace(&self) -> bool { matches!(self.kind(), DeclarableKind::Namespace) }

    #[inline]
    pub unsafe fn is_macro(&self) -> bool { self.is_torque_macro() || self.is_extern_macro() }

    #[inline]
    pub unsafe fn is_torque_macro(&self) -> bool {
        matches!(self.kind(), DeclarableKind::TorqueMacro) || self.is_method()
    }

    #[inline]
    pub unsafe fn is_method(&self) -> bool { matches!(self.kind(), DeclarableKind::Method) }

    #[inline]
    pub unsafe fn is_extern_macro(&self) -> bool { matches!(self.kind(), DeclarableKind::ExternMacro) }

    #[inline]
    pub unsafe fn is_intrinsic(&self) -> bool { matches!(self.kind(), DeclarableKind::Intrinsic) }

    #[inline]
    pub unsafe fn is_builtin(&self) -> bool { matches!(self.kind(), DeclarableKind::Builtin) }

    #[inline]
    pub unsafe fn is_runtime_function(&self) -> bool { matches!(self.kind(), DeclarableKind::RuntimeFunction) }

    #[inline]
    pub unsafe fn is_generic_callable(&self) -> bool { matches!(self.kind(), DeclarableKind::GenericCallable) }

    #[inline]
    pub unsafe fn is_generic_type(&self) -> bool { matches!(self.kind(), DeclarableKind::GenericType) }

    #[inline]
    pub unsafe fn is_type_alias(&self) -> bool { matches!(self.kind(), DeclarableKind::TypeAlias) }

    #[inline]
    pub unsafe fn is_extern_constant(&self) -> bool { matches!(self.kind(), DeclarableKind::ExternConstant) }

    #[inline]
    pub unsafe fn is_namespace_constant(&self) -> bool { matches!(self.kind(), DeclarableKind::NamespaceConstant) }

    #[inline]
    pub unsafe fn is_value(&self) -> bool { self.is_extern_constant() || self.is_namespace_constant() }

    #[inline]
    pub unsafe fn is_scope(&self) -> bool { self.is_namespace() || self.is_callable() }

    #[inline]
    pub unsafe fn is_callable(&self) -> bool {
        self.is_macro() || self.is_builtin() || self.is_runtime_function() || self.is_intrinsic() || self.is_method()
    }

    #[inline(always)]
    pub unsafe fn dyn_type_name(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<DeclarableVtable>>()).type_name)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"<<unknown>>".p() }

    #[inline]
    pub unsafe fn parent_scope(&self) -> Ptr<Scope> { self.parent_scope }

    /// The SourcePosition of the whole declarable. For example, for a macro
    /// this will encompass not only the signature, but also the body.
    #[inline]
    pub unsafe fn position(&self) -> SourcePosition { self.position }

    #[inline]
    pub unsafe fn set_position(&self, position: Ptr<SourcePosition>) { self.m().position = *position; }

    /// The SourcePosition of the identifying name of the declarable. For example,
    /// for a macro this will be the SourcePosition of the name.
    /// Note that this SourcePosition might not make sense for all kinds of
    /// declarables, in that case, the default SourcePosition is returned.
    #[inline]
    pub unsafe fn identifier_position(&self) -> SourcePosition {
        if self.identifier_position.source.is_valid() { self.identifier_position } else { self.position }
    }

    #[inline]
    pub unsafe fn set_identifier_position(&self, position: Ptr<SourcePosition>) {
        self.m().identifier_position = *position;
    }

    #[inline]
    pub unsafe fn is_user_defined(&self) -> bool { self.is_user_defined }

    #[inline]
    pub unsafe fn set_is_user_defined(&self, is_user_defined: bool) { self.m().is_user_defined = is_user_defined; }

    #[inline]
    pub unsafe fn new(kind: DeclarableKind) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(DECLARABLE_VTABLE)),
            kind,
            parent_scope: *ContextualVariable::<CurrentScope, Ptr<Scope>>::get(),
            position: *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            identifier_position: SourcePosition::invalid(),
            is_user_defined: true,
        }
    }
}

pub static DECLARABLE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque10DeclarableE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarableVtable {
    pub destroy: unsafe fn(*mut Declarable),
    pub delete: unsafe fn(*mut Declarable),
    pub type_name: unsafe fn(*const Declarable) -> *const i8,
}

impl rt::Destroy for Declarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Declarable) { Declarable::destroy(&*this) }
}

pub static DECLARABLE_VTABLE: rt::Const<(rt::VTable<DeclarableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: DeclarableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
    },
},));

/// Information about what code caused a specialization to exist. This is used
/// for error reporting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationRequester {
    /// The position of the expression that caused this specialization.
    pub position: SourcePosition,
    /// The Scope which contains the expression that caused this specialization.
    /// It may in turn also be within a specialization, which allows us to print
    /// the stack of requesters when an error occurs.
    pub scope: Ptr<Scope>,
    /// The name of the specialization.
    pub name: string,
}

impl SpecializationRequester {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { position: other.position, scope: other.scope, name: string::new_copy(other.name.p()) }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().position = other.position;
        self.m().scope = other.scope;
        self.name.assign_str_str_2(other.name.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }

    #[inline]
    pub unsafe fn none(ret: Ptr<Self>) {
        ret.construct(
            SourcePosition::invalid(),
            Ptr::null(),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
    }

    #[inline]
    pub unsafe fn is_none(&self) -> bool {
        self.position.eq(Ptr::to(&mut SourcePosition::invalid()))
            && self.scope.is_null()
            && eq_str(self.name.p(), Ptr::new(rt::EMPTY.as_ptr()))
    }
}

impl rt::Destroy for SpecializationRequester {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationRequester) { SpecializationRequester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub base: Declarable,
    pub declarations: UnorderedMapDeclarable,
    /// If this Scope was created for specializing a generic type or callable,
    /// then {requester} refers to the place that caused the specialization so we
    /// can construct useful error messages.
    pub requester: SpecializationRequester,
}

rt::derives!(Scope, base: Declarable);

impl Scope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SCOPE_VTABLE));
        self.requester.destroy();
        self.declarations.destroy_3();
        Declarable::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_scope() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"scope".p() }

    #[inline]
    pub unsafe fn construct(&self, kind: DeclarableKind) {
        *self.p().cast::<Declarable>().m() = Declarable::new(kind);

        self.m().vptr = Ptr::new(rt::table!(SCOPE_VTABLE));
        self.m().declarations = UnorderedMapDeclarable::new();

        SpecializationRequester::none(self.requester.p());
    }

    #[inline]
    pub unsafe fn lookup_shallow(
        &self,
        ret: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
        name: Ptr<QualifiedName>,
    ) {
        if !name.has_namespace_qualification() {
            *ret.m() = vector::new_copy_2(self.declarations.index_copy_4(name.name.p()));
            return;
        }
        let mut child: Ptr<Self> = Ptr::null();
        let range: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>> =
            self.declarations.index_copy_4(name.namespace_qualification.front());
        for declarable in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            let scope: Ptr<Self> = Self::dynamic_cast(declarable);
            if !scope.is_null() {
                if !child.is_null() {
                    {
                        report_error_4::<Ptr<string>, 30, string>(
                            Ptr::new(rt::literal(b"ambiguous reference to scope \0")),
                            name.namespace_qualification.front(),
                        );
                        return rt::nothing();
                    };
                }
                child = scope;
            }
        }
        if child.is_null() {
            *ret.m() = vector::new();
            return;
        }
        {
            rt::temp!(t, QualifiedName);
            rt::ok!(child.lookup_shallow(ret, {
                name.drop_first_namespace_qualification(t.p());
                t.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn add_declarable<T: Copy>(&self, name: Ptr<string>, declarable: Ptr<T>) -> Ptr<T> {
        self.declarations.index_copy_4(name).push_back_move_4(declarable.cast());
        declarable
    }

    #[inline]
    pub unsafe fn get_specialization_requester(&self) -> Ptr<SpecializationRequester> { self.requester.p() }

    #[inline]
    pub unsafe fn set_specialization_requester(&self, requester: Ptr<SpecializationRequester>) {
        self.requester.assign(requester);
    }
}

pub static SCOPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque5ScopeE",
    DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeVtable {
    pub destroy: unsafe fn(*mut Scope),
    pub delete: unsafe fn(*mut Scope),
    pub type_name: unsafe fn(*const Scope) -> *const i8,
}

impl rt::Destroy for Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scope) { Scope::destroy(&*this) }
}

pub static SCOPE_VTABLE: rt::Const<(rt::VTable<ScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: SCOPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ScopeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Namespace {
    pub base: Scope,
    pub name: string,
}

rt::derives!(Namespace, base: Scope);

impl Namespace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NamespaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NAMESPACE_VTABLE));
        self.name.destroy();
        Scope::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_namespace() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"namespace".p() }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>) {
        Scope::construct(self, DeclarableKind::Namespace);

        self.m().vptr = Ptr::new(rt::table!(NAMESPACE_VTABLE));
        self.m().name = string::new_copy(name);
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.name.p() }
}

pub static NAMESPACE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9NamespaceE",
    SCOPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceVtable {
    pub destroy: unsafe fn(*mut Namespace),
    pub delete: unsafe fn(*mut Namespace),
    pub type_name: unsafe fn(*const Namespace) -> *const i8,
}

impl rt::Destroy for Namespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut Namespace) { Namespace::destroy(&*this) }
}

pub static NAMESPACE_VTABLE: rt::Const<(rt::VTable<NamespaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NAMESPACE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: NamespaceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
    },
},));

rt::forward!(Namespace as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Namespace> = Self::dynamic_cast);

#[inline]
pub unsafe fn current_namespace() -> Ptr<Namespace> {
    let mut scope = *ContextualVariable::<CurrentScope, Ptr<Scope>>::get();
    loop {
        let n: Ptr<Namespace> = Namespace::dynamic_cast(scope.cast());
        if !n.is_null() {
            return n;
        }
        scope = scope.parent_scope();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Declarable,
    pub type_: Ptr<Type>,
    pub name: Ptr<Identifier>,
    pub value: OptionalVisitResult,
}

rt::derives!(Value, base: Declarable);

impl Value {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUE_VTABLE));
        self.value.destroy();
        Declarable::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_value() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"value".p() }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<Identifier> { self.name }

    #[inline]
    pub unsafe fn is_const(&self) -> bool { true }

    #[inline]
    pub unsafe fn value(&self, ret: Ptr<VisitResult>) { ret.construct_copy(self.value.deref_2()); }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<Type> { self.type_ }

    #[inline]
    pub unsafe fn set_value(&self, value: Ptr<VisitResult>) {
        // DCHECK(!value);
        self.value.assign_value(value);
    }

    #[inline]
    pub unsafe fn construct(&self, kind: DeclarableKind, type_: Ptr<Type>, name: Ptr<Identifier>) {
        *self.p().cast::<Declarable>().m() = Declarable::new(kind);

        self.m().vptr = Ptr::new(rt::table!(VALUE_VTABLE));
        self.m().type_ = type_;
        self.m().name = name;
        self.m().value = OptionalVisitResult::new();
    }
}

pub static VALUE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque5ValueE",
    DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueVtable {
    pub destroy: unsafe fn(*mut Value),
    pub delete: unsafe fn(*mut Value),
    pub type_name: unsafe fn(*const Value) -> *const i8,
    pub is_const: unsafe fn(*const Value) -> bool,
}

impl rt::Destroy for Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Value) { Value::destroy(&*this) }
}

pub static VALUE_VTABLE: rt::Const<(rt::VTable<ValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: VALUE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ValueVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        is_const: |p0| unsafe { (*p0).is_const() },
    },
},));

rt::forward!(Value as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Value> = Self::dynamic_cast);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstant {
    pub base: Value,
    pub external_name: string,
    pub body: Ptr<Expression>,
}

rt::derives!(NamespaceConstant, base: Value);

impl NamespaceConstant {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NamespaceConstantVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NAMESPACE_CONSTANT_VTABLE));
        self.external_name.destroy();
        Value::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_namespace_constant() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"constant".p() }

    #[inline]
    pub unsafe fn external_name(&self) -> Ptr<string> { self.external_name.p() }

    #[inline]
    pub unsafe fn body(&self) -> Ptr<Expression> { self.body }

    #[inline]
    pub unsafe fn construct(
        &self,
        constant_name: Ptr<Identifier>,
        external_name: Ptr<string>,
        type_: Ptr<Type>,
        body: Ptr<Expression>,
    ) {
        Value::construct(self, DeclarableKind::NamespaceConstant, type_, constant_name);

        self.m().vptr = Ptr::new(rt::table!(NAMESPACE_CONSTANT_VTABLE));
        self.m().external_name = string::new_move(external_name);
        self.m().body = body;
    }
}

pub static NAMESPACE_CONSTANT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17NamespaceConstantE",
        VALUE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantVtable {
    pub destroy: unsafe fn(*mut NamespaceConstant),
    pub delete: unsafe fn(*mut NamespaceConstant),
    pub type_name: unsafe fn(*const NamespaceConstant) -> *const i8,
    pub is_const: unsafe fn(*const NamespaceConstant) -> bool,
}

pub static NAMESPACE_CONSTANT_VTABLE: rt::Const<(rt::VTable<NamespaceConstantVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NAMESPACE_CONSTANT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: NamespaceConstantVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
            is_const: |p0| unsafe { Ptr::new(p0 as *mut Value).is_const() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstant {
    pub base: Value,
}

rt::derives!(ExternConstant, base: Value);

impl ExternConstant {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternConstantVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Value::destroy(self); }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"constant".p() }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<Identifier>, type_: Ptr<Type>, value: Ptr<string>) {
        Value::construct(self, DeclarableKind::ExternConstant, type_, name);

        self.m().vptr = Ptr::new(rt::table!(EXTERN_CONSTANT_VTABLE));
        {
            rt::temp!(t, VisitResult);
            self.set_value({
                t.p().construct(type_, value);
                t.live()
            });
        }
    }
}

pub static EXTERN_CONSTANT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14ExternConstantE", VALUE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstantVtable {
    pub destroy: unsafe fn(*mut ExternConstant),
    pub delete: unsafe fn(*mut ExternConstant),
    pub type_name: unsafe fn(*const ExternConstant) -> *const i8,
    pub is_const: unsafe fn(*const ExternConstant) -> bool,
}

pub static EXTERN_CONSTANT_VTABLE: rt::Const<(rt::VTable<ExternConstantVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: EXTERN_CONSTANT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ExternConstantVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        is_const: |p0| unsafe { Ptr::new(p0 as *mut Value).is_const() },
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputType {
    CSA,
    CCDebug,
}

impl OutputType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CSA as i32 || number > Self::CCDebug as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable {
    pub base: Scope,
    pub external_name: string,
    pub readable_name: string,
    pub signature: Signature,
    pub returns: usize,
    pub body: optional_2<Ptr<Statement>>,
}

rt::derives!(Callable, base: Scope);

impl Callable {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALLABLE_VTABLE));
        self.signature.destroy();
        self.readable_name.destroy();
        self.external_name.destroy();
        Scope::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_callable() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"callable".p() }

    #[inline]
    pub unsafe fn external_name(&self) -> Ptr<string> { self.external_name.p() }

    #[inline]
    pub unsafe fn readable_name(&self) -> Ptr<string> { self.readable_name.p() }

    #[inline]
    pub unsafe fn signature(&self) -> Ptr<Signature> { self.signature.p() }

    #[inline]
    pub unsafe fn is_transitioning(&self) -> bool { self.signature().transitioning }

    #[inline]
    pub unsafe fn parameter_names(&self) -> Ptr<NameVector> { self.signature.parameter_names.p() }

    #[inline]
    pub unsafe fn has_return_value(&self) -> bool { !self.signature.return_type.is_void_or_never() }

    #[inline]
    pub unsafe fn increment_returns(&self) { self.m().returns = self.returns.wrapping_add(1); }

    #[inline]
    pub unsafe fn has_returns(&self) -> bool { self.returns != 0 }

    #[inline]
    pub unsafe fn body(&self) -> optional_2<Ptr<Statement>> { self.body }

    #[inline]
    pub unsafe fn is_external(&self) -> bool { !self.body.has_value() }

    #[inline(always)]
    pub unsafe fn dyn_should_be_inlined(&self, output_type: OutputType) -> bool {
        ((*self.p().cast::<Ptr<CallableVtable>>()).should_be_inlined)(self.p().raw(), output_type as i32)
    }

    #[inline]
    pub unsafe fn should_be_inlined(&self, output_type: OutputType) -> bool { false }

    #[inline]
    pub unsafe fn should_generate_external_code(&self, output_type: OutputType) -> bool {
        !self.dyn_should_be_inlined(output_type)
    }

    #[inline]
    pub unsafe fn prefix_name_for_cc_output(ret: Ptr<string>, name: Ptr<string>) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        add_str_copy(ret, c"TqRuntime".p(), name);
    }

    #[inline]
    pub unsafe fn prefix_name_for_cc_debug_output(ret: Ptr<string>, name: Ptr<string>) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        add_str_copy(ret, c"TqDebug".p(), name);
    }

    #[inline(always)]
    pub unsafe fn dyn_cc_name(&self, ret: Ptr<string>) {
        ((*self.p().cast::<Ptr<CallableVtable>>()).cc_name)(ret.raw(), self.p().raw())
    }

    /// Name to use in runtime C++ code.
    #[inline]
    pub unsafe fn cc_name(&self, ret: Ptr<string>) { Self::prefix_name_for_cc_output(ret, self.external_name()); }

    #[inline(always)]
    pub unsafe fn dyn_cc_debug_name(&self, ret: Ptr<string>) {
        ((*self.p().cast::<Ptr<CallableVtable>>()).cc_debug_name)(ret.raw(), self.p().raw())
    }

    /// Name to use in debug C++ code.
    #[inline]
    pub unsafe fn cc_debug_name(&self, ret: Ptr<string>) {
        Self::prefix_name_for_cc_debug_output(ret, self.external_name());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: DeclarableKind,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        signature: Ptr<Signature>,
        body: optional_2<Ptr<Statement>>,
    ) {
        Scope::construct(self, kind);

        self.m().vptr = Ptr::new(rt::table!(CALLABLE_VTABLE));
        self.m().external_name = string::new_move(external_name);

        self.m().readable_name = string::new_move(readable_name);

        self.signature.construct_move(signature);
        self.m().returns = 0;
        self.m().body = body;
        // DCHECK(!body || *body);
    }
}

pub static CALLABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque8CallableE",
    SCOPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableVtable {
    pub destroy: unsafe fn(*mut Callable),
    pub delete: unsafe fn(*mut Callable),
    pub type_name: unsafe fn(*const Callable) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Callable, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const Callable),
    pub cc_debug_name: unsafe fn(*mut string, *const Callable),
}

impl rt::Destroy for Callable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Callable) { Callable::destroy(&*this) }
}

pub static CALLABLE_VTABLE: rt::Const<(rt::VTable<CallableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CALLABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: CallableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe { (*p0).should_be_inlined(OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { (*p1).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { (*p1).cc_debug_name(Ptr::new(p0)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Macro {
    pub base: Callable,
    pub used: bool,
    pub supports_tsa: bool,
}

rt::derives!(Macro, base: Callable);

impl Macro {
    #[inline]
    pub unsafe fn destroy(&self) { Callable::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_macro() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"macro".p() }

    #[inline]
    pub unsafe fn should_be_inlined(&self, output_type: OutputType) -> bool {
        let range = self.signature().labels.p();
        for label in rt::each(range.begin().__i, range.end().__i) {
            for type_ in rt::values(label.types.begin().__i, label.types.end().__i) {
                if type_.struct_supertype().to_bool() {
                    return true;
                }
            }
        }
        // Intrinsics that are used internally in Torque and implemented as torque
        // code should be inlined and not generate C++ definitions.
        if *self.readable_name().index(0) as u8 == b'%' {
            return true;
        }
        Callable::should_be_inlined(self, output_type)
    }

    #[inline]
    pub unsafe fn set_used(&self) { self.m().used = true; }

    #[inline]
    pub unsafe fn is_used(&self) -> bool { self.used }

    #[inline]
    pub unsafe fn set_supports_tsa(&self, supports_tsa: bool) { self.m().supports_tsa = supports_tsa; }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: DeclarableKind,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        signature: Ptr<Signature>,
        body: optional_2<Ptr<Statement>>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                self,
                kind,
                {
                    *t.p().m() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_move(readable_name);
                    t_2.live()
                },
                {
                    t_3.p().construct_copy(signature);
                    t_3.live()
                },
                body,
            );
        }
        let _part = rt::part(self.p().cast::<Callable>());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_VTABLE));
        self.m().used = false;
        self.m().supports_tsa = false;
        if signature.parameter_types.var_args {
            {
                report_error_with_arg::<Ptr<[i8; 38]>, [i8; 38]>(Ptr::new(rt::literal(
                    b"Varargs are not supported for macros.\0",
                )));
                return rt::nothing();
            };
        }
    }
}

pub static MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque5MacroE",
    CALLABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroVtable {
    pub destroy: unsafe fn(*mut Macro),
    pub delete: unsafe fn(*mut Macro),
    pub type_name: unsafe fn(*const Macro) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Macro, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const Macro),
    pub cc_debug_name: unsafe fn(*mut string, *const Macro),
}

impl rt::Destroy for Macro {
    #[inline(always)]
    unsafe fn destroy(this: *mut Macro) { Macro::destroy(&*this) }
}

pub static MACRO_VTABLE: rt::Const<(rt::VTable<MacroVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MACRO_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: MacroVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe { (*p0).should_be_inlined(OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_debug_name(Ptr::new(p0)) },
    },
},));

rt::forward!(Macro as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Macro> = Self::dynamic_cast);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacro {
    pub base: Macro,
    pub external_assembler_name: string,
}

rt::derives!(ExternMacro, base: Macro);

impl ExternMacro {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternMacroVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERN_MACRO_VTABLE));
        self.external_assembler_name.destroy();
        Macro::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast_mut(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_extern_macro() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_extern_macro() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"ExternMacro".p() }

    #[inline]
    pub unsafe fn external_assembler_name(&self) -> Ptr<string> { self.external_assembler_name.p() }

    #[inline]
    pub unsafe fn cc_name(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string_string_copy(
                ret,
                {
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"TorqueRuntimeMacroShims::".p(), self.external_assembler_name());
                            t.live()
                        },
                        c"::".p(),
                    );
                    t_2.live()
                },
                self.external_name(),
            );
        }
    }

    #[inline]
    pub unsafe fn cc_debug_name(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string_string_copy(
                ret,
                {
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"TorqueDebugMacroShims::".p(), self.external_assembler_name());
                            t.live()
                        },
                        c"::".p(),
                    );
                    t_2.live()
                },
                self.external_name(),
            );
        }
    }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, external_assembler_name: Ptr<string>, signature: Ptr<Signature>) {
        rt::ok!(Macro::construct(
            self,
            DeclarableKind::ExternMacro,
            Ptr::to(&mut rt::scoped(string::new_copy(name)).0),
            Ptr::to(&mut rt::scoped(string::new_copy(name)).0),
            signature,
            optional_2::from_nullopt_t(NULLOPT)
        ));

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERN_MACRO_VTABLE));
        self.m().external_assembler_name = string::new_move(external_assembler_name);
    }
}

pub static EXTERN_MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11ExternMacroE", MACRO_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacroVtable {
    pub destroy: unsafe fn(*mut ExternMacro),
    pub delete: unsafe fn(*mut ExternMacro),
    pub type_name: unsafe fn(*const ExternMacro) -> *const i8,
    pub should_be_inlined: unsafe fn(*const ExternMacro, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const ExternMacro),
    pub cc_debug_name: unsafe fn(*mut string, *const ExternMacro),
}

pub static EXTERN_MACRO_VTABLE: rt::Const<(rt::VTable<ExternMacroVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: EXTERN_MACRO_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ExternMacroVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe { Ptr::new(p0 as *mut Macro).should_be_inlined(OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { (*p1).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { (*p1).cc_debug_name(Ptr::new(p0)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacro {
    pub base: Callable,
    pub used: bool,
    pub supports_tsa: bool,
    pub exported_to_csa: bool,
}

rt::derives!(TorqueMacro, base: Callable);

impl TorqueMacro {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TorqueMacroVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { self.p().cast::<Macro>().destroy(); }

    #[inline]
    pub unsafe fn dynamic_cast_mut(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_torque_macro() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_torque_macro() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"TorqueMacro".p() }

    #[inline]
    pub unsafe fn is_exported_to_csa(&self) -> bool { self.exported_to_csa }

    #[inline]
    pub unsafe fn cc_name(&self, ret: Ptr<string>) {
        // Exported functions must have unique and C++-friendly readable names, so
        // prefer those wherever possible.
        Callable::prefix_name_for_cc_output(
            ret,
            if self.is_exported_to_csa() { self.readable_name() } else { self.external_name() },
        );
    }

    #[inline]
    pub unsafe fn cc_debug_name(&self, ret: Ptr<string>) {
        // Exported functions must have unique and C++-friendly readable names, so
        // prefer those wherever possible.
        Callable::prefix_name_for_cc_debug_output(
            ret,
            if self.is_exported_to_csa() { self.readable_name() } else { self.external_name() },
        );
    }

    #[inline]
    pub unsafe fn construct_with_kind(
        &self,
        kind: DeclarableKind,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        signature: Ptr<Signature>,
        body: optional_2<Ptr<Statement>>,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        rt::ok!(self.p().cast::<Macro>().construct(
            kind,
            Ptr::to(&mut rt::scoped(string::new_move(external_name)).0),
            Ptr::to(&mut rt::scoped(string::new_move(readable_name)).0),
            signature,
            body
        ));

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TORQUE_MACRO_VTABLE));
        self.m().exported_to_csa = exported_to_csa;
        self.set_is_user_defined(is_user_defined);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        signature: Ptr<Signature>,
        body: optional_2<Ptr<Statement>>,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        rt::ok!(self.construct_with_kind(
            DeclarableKind::TorqueMacro,
            Ptr::to(&mut rt::scoped(string::new_move(external_name)).0),
            Ptr::to(&mut rt::scoped(string::new_move(readable_name)).0),
            signature,
            body,
            is_user_defined,
            exported_to_csa
        ));
    }
}

pub static TORQUE_MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11TorqueMacroE", MACRO_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroVtable {
    pub destroy: unsafe fn(*mut TorqueMacro),
    pub delete: unsafe fn(*mut TorqueMacro),
    pub type_name: unsafe fn(*const TorqueMacro) -> *const i8,
    pub should_be_inlined: unsafe fn(*const TorqueMacro, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const TorqueMacro),
    pub cc_debug_name: unsafe fn(*mut string, *const TorqueMacro),
}

impl rt::Destroy for TorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMacro) { TorqueMacro::destroy(&*this) }
}

pub static TORQUE_MACRO_VTABLE: rt::Const<(rt::VTable<TorqueMacroVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TORQUE_MACRO_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TorqueMacroVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe { Ptr::new(p0 as *mut Macro).should_be_inlined(OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { (*p1).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { (*p1).cc_debug_name(Ptr::new(p0)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Method {
    pub base: TorqueMacro,
    pub aggregate_type: Ptr<AggregateType>,
}

rt::derives!(Method, base: TorqueMacro);

impl Method {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MethodVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { TorqueMacro::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_method() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"Method".p() }

    #[inline]
    pub unsafe fn should_be_inlined(&self, output_type: OutputType) -> bool {
        self.p().cast::<Macro>().should_be_inlined(output_type)
            || (*self.signature().parameter_types.types.index(self.signature().implicit_count)).is_struct_type()
    }

    #[inline]
    pub unsafe fn aggregate_type(&self) -> Ptr<AggregateType> { self.aggregate_type }

    #[inline]
    pub unsafe fn construct(
        &self,
        aggregate_type: Ptr<AggregateType>,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        signature: Ptr<Signature>,
        body: Ptr<Statement>,
    ) {
        rt::ok!(TorqueMacro::construct_with_kind(
            self,
            DeclarableKind::Method,
            Ptr::to(&mut rt::scoped(string::new_move(external_name)).0),
            Ptr::to(&mut rt::scoped(string::new_move(readable_name)).0),
            signature,
            optional_2::from_value_2(body),
            true,
            false
        ));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(METHOD_VTABLE));
        self.m().aggregate_type = aggregate_type;
    }
}

pub static METHOD_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque6MethodE",
    TORQUE_MACRO_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodVtable {
    pub destroy: unsafe fn(*mut Method),
    pub delete: unsafe fn(*mut Method),
    pub type_name: unsafe fn(*const Method) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Method, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const Method),
    pub cc_debug_name: unsafe fn(*mut string, *const Method),
}

pub static METHOD_VTABLE: rt::Const<(rt::VTable<MethodVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: METHOD_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: MethodVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe { (*p0).should_be_inlined(OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { Ptr::new(p1 as *mut TorqueMacro).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { Ptr::new(p1 as *mut TorqueMacro).cc_debug_name(Ptr::new(p0)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin {
    pub base: Callable,
    pub kind: BuiltinKind,
    pub flags: Flags<BuiltinFlag, i32>,
    pub use_counter_name: OptionalStringBasicString,
}

rt::derives!(Builtin, base: Callable);

impl Builtin {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BuiltinVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BUILTIN_VTABLE));
        self.use_counter_name.destroy();
        Callable::destroy(self);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinKind {
    Stub,
    FixedArgsJavaScript,
    VarArgsJavaScript,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinFlag {
    None = 0,
    CustomInterfaceDescriptor = 1 << 0,
    SupportsTSA = 1 << 1,
}

impl Builtin {
    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_builtin() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"builtin".p() }

    #[inline]
    pub unsafe fn kind(&self) -> BuiltinKind { self.kind }

    #[inline]
    pub unsafe fn use_counter_name(&self, ret: Ptr<OptionalStringBasicString>) {
        ret.construct_copy(self.use_counter_name.p());
    }

    #[inline]
    pub unsafe fn is_stub(&self) -> bool { matches!(self.kind, BuiltinKind::Stub) }

    #[inline]
    pub unsafe fn is_var_args_java_script(&self) -> bool { matches!(self.kind, BuiltinKind::VarArgsJavaScript) }

    #[inline]
    pub unsafe fn is_fixed_args_java_script(&self) -> bool { matches!(self.kind, BuiltinKind::FixedArgsJavaScript) }

    #[inline]
    pub unsafe fn is_java_script(&self) -> bool { self.is_var_args_java_script() || self.is_fixed_args_java_script() }

    #[inline]
    pub unsafe fn has_custom_interface_descriptor(&self) -> bool {
        bitand_4(self.flags, BuiltinFlag::CustomInterfaceDescriptor).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        kind: BuiltinKind,
        flags: Flags<BuiltinFlag, i32>,
        signature: Ptr<Signature>,
        use_counter_name: Ptr<OptionalStringBasicString>,
        body: optional_2<Ptr<Statement>>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                self,
                DeclarableKind::Builtin,
                {
                    *t.p().m() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_move(readable_name);
                    t_2.live()
                },
                {
                    t_3.p().construct_copy(signature);
                    t_3.live()
                },
                body,
            );
        }

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BUILTIN_VTABLE));
        self.m().kind = kind;
        self.m().flags = flags;
        self.use_counter_name.construct_copy(use_counter_name);
    }
}

pub static BUILTIN_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7BuiltinE",
    CALLABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinVtable {
    pub destroy: unsafe fn(*mut Builtin),
    pub delete: unsafe fn(*mut Builtin),
    pub type_name: unsafe fn(*const Builtin) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Builtin, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const Builtin),
    pub cc_debug_name: unsafe fn(*mut string, *const Builtin),
}

pub static BUILTIN_VTABLE: rt::Const<(rt::VTable<BuiltinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BUILTIN_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: BuiltinVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Callable).should_be_inlined(OutputType::from_raw(p1))
        },
        cc_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_debug_name(Ptr::new(p0)) },
    },
},));

rt::forward!(Builtin as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Builtin> = Self::dynamic_cast);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunction {
    pub base: Callable,
}

rt::derives!(RuntimeFunction, base: Callable);

impl RuntimeFunction {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RuntimeFunctionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Callable::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_runtime_function() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"runtime".p() }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, signature: Ptr<Signature>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                self,
                DeclarableKind::RuntimeFunction,
                {
                    *t.p().m() = string::new_copy(name);
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_copy(name);
                    t_2.live()
                },
                {
                    t_3.p().construct_copy(signature);
                    t_3.live()
                },
                optional_2::from_nullopt_t(NULLOPT),
            );
        }
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUNTIME_FUNCTION_VTABLE));
    }
}

pub static RUNTIME_FUNCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15RuntimeFunctionE",
        CALLABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunctionVtable {
    pub destroy: unsafe fn(*mut RuntimeFunction),
    pub delete: unsafe fn(*mut RuntimeFunction),
    pub type_name: unsafe fn(*const RuntimeFunction) -> *const i8,
    pub should_be_inlined: unsafe fn(*const RuntimeFunction, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const RuntimeFunction),
    pub cc_debug_name: unsafe fn(*mut string, *const RuntimeFunction),
}

pub static RUNTIME_FUNCTION_VTABLE: rt::Const<(rt::VTable<RuntimeFunctionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RUNTIME_FUNCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: RuntimeFunctionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Callable).should_be_inlined(OutputType::from_raw(p1))
        },
        cc_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_debug_name(Ptr::new(p0)) },
    },
},));

rt::forward!(RuntimeFunction as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<RuntimeFunction> = Self::dynamic_cast);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intrinsic {
    pub base: Callable,
}

rt::derives!(Intrinsic, base: Callable);

impl Intrinsic {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IntrinsicVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Callable::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_intrinsic() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"intrinsic".p() }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, signature: Ptr<Signature>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                self,
                DeclarableKind::Intrinsic,
                {
                    *t.p().m() = string::new_copy(name);
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_copy(name);
                    t_2.live()
                },
                {
                    t_3.p().construct_copy(signature);
                    t_3.live()
                },
                optional_2::from_nullopt_t(NULLOPT),
            );
        }
        let _part = rt::part(self.p().cast::<Callable>());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTRINSIC_VTABLE));
        if signature.parameter_types.var_args {
            {
                report_error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(Ptr::new(rt::literal(
                    b"Varargs are not supported for intrinsics.\0",
                )));
                return rt::nothing();
            };
        }
    }
}

pub static INTRINSIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9IntrinsicE",
    CALLABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicVtable {
    pub destroy: unsafe fn(*mut Intrinsic),
    pub delete: unsafe fn(*mut Intrinsic),
    pub type_name: unsafe fn(*const Intrinsic) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Intrinsic, i32) -> bool,
    pub cc_name: unsafe fn(*mut string, *const Intrinsic),
    pub cc_debug_name: unsafe fn(*mut string, *const Intrinsic),
}

pub static INTRINSIC_VTABLE: rt::Const<(rt::VTable<IntrinsicVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: INTRINSIC_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: IntrinsicVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
        should_be_inlined: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Callable).should_be_inlined(OutputType::from_raw(p1))
        },
        cc_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_name(Ptr::new(p0)) },
        cc_debug_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Callable).cc_debug_name(Ptr::new(p0)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeConstraint {
    pub upper_bound: optional_2<Ptr<Type>>,
}

impl TypeConstraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { upper_bound: optional_2::new() } }

    #[inline]
    pub unsafe fn unconstrained() -> Self { Self::new() }

    #[inline]
    pub unsafe fn subtype_constraint(upper_bound: Ptr<Type>) -> Self {
        let mut result: Self = Self::new();
        result.upper_bound = optional_2::from_value_2(upper_bound);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarable<SpecializationType, DeclarationType> {
    pub base: Declarable,
    pub name: string,
    pub generic_declaration: DeclarationType,
    pub specializations: unordered_map<TypeVector, SpecializationType, hash<TypeVector>, equal_to<TypeVector>>,
    pub constraints: OptionalTypeConstraint,
    pub _of: PhantomData<SpecializationType>,
}

rt::derives!([SpecializationType: Copy, DeclarationType: Copy] GenericDeclarable<SpecializationType, DeclarationType>, base: Declarable);

impl GenericDeclarable<Ptr<Type>, Ptr<GenericTypeDeclaration>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GENERIC_DECLARABLE_TYPE_VTABLE));
        self.constraints.destroy_3();
        self.specializations.destroy_3();
        self.name.destroy();
        Declarable::destroy(self);
    }

    #[inline]
    pub unsafe fn declaration(&self) -> Ptr<TypeDeclaration> { self.generic_declaration.declaration }

    #[inline]
    pub unsafe fn generic_parameters(&self) -> Ptr<crate::lib::vector::GenericParameters> {
        self.generic_declaration.generic_parameters.p()
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: DeclarableKind,
        name: Ptr<string>,
        generic_declaration: Ptr<GenericTypeDeclaration>,
    ) {
        *self.p().cast::<Declarable>().m() = Declarable::new(kind);

        self.m().vptr = Ptr::new(rt::table!(GENERIC_DECLARABLE_TYPE_VTABLE));
        self.m().name = string::new_copy(name);

        self.m().generic_declaration = generic_declaration;
        self.m().specializations = UnorderedMapType::new();

        self.m().constraints = OptionalTypeConstraint::new();
        // DCHECK(!generic_declaration->generic_parameters.empty());
    }
}

impl GenericDeclarable<Ptr<Callable>, Ptr<GenericCallableDeclaration>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GENERIC_DECLARABLE_CALLABLE_VTABLE));
        self.constraints.destroy_3();
        self.specializations.destroy_3();
        self.name.destroy();
        Declarable::destroy(self);
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.name.p() }

    #[inline]
    pub unsafe fn declaration(&self) -> Ptr<CallableDeclaration> { self.generic_declaration.declaration }

    #[inline]
    pub unsafe fn generic_parameters(&self) -> Ptr<crate::lib::vector::GenericParameters> {
        self.generic_declaration.generic_parameters.p()
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: DeclarableKind,
        name: Ptr<string>,
        generic_declaration: Ptr<GenericCallableDeclaration>,
    ) {
        *self.p().cast::<Declarable>().m() = Declarable::new(kind);

        self.m().vptr = Ptr::new(rt::table!(GENERIC_DECLARABLE_CALLABLE_VTABLE));
        self.m().name = string::new_copy(name);

        self.m().generic_declaration = generic_declaration;
        self.m().specializations = UnorderedMapCallable::new();

        self.m().constraints = OptionalTypeConstraint::new();
        // DCHECK(!generic_declaration->generic_parameters.empty());
    }
}

impl<T: Copy, U: Copy> GenericDeclarable<Ptr<T>, Ptr<U>> {
    #[inline]
    pub unsafe fn add_specialization(&self, type_arguments: Ptr<TypeVector>, specialization: Ptr<T>)
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<TypeVector, Ptr<T>>, pair<TypeVector, Ptr<T>>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<TypeVector, Ptr<T>>, pair<TypeVector, Ptr<T>>>>,
            >,
        >: rt::Destroy,
        Self: GenericParameters,
        pair<TypeVector, Ptr<T>>: New<TypeVector, Ptr<TypeVector>>,
    {
        // DCHECK_EQ(0, specializations.count(type_arguments));
        {
            rt::local!(violation, OptionalStringBasicString);
            rt::ok!(find_constraint_violation(violation, type_arguments, rt::ok!(self.constraints())));
            let _violation = rt::guard(violation);
            if violation.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        ({
                            error_with_arg::<Ptr<string>, string>(t.p(), (*violation).deref_mut());
                            t.live()
                        })
                        .throw();
                        return rt::nothing();
                    }
                }
            }
        }
        *self.specializations.index_copy_4(type_arguments).m() = specialization;
    }

    #[inline]
    pub unsafe fn get_specialization(&self, type_arguments: Ptr<TypeVector>) -> optional_2<Ptr<T>> {
        let it: __hash_map_const_iterator<
            __hash_const_iterator<Ptr<__hash_node<__hash_value_type<TypeVector, Ptr<T>>, pair<TypeVector, Ptr<T>>>>>,
        > = self.specializations.find_4(type_arguments);
        if !eq_hash_const_iterator(it, self.specializations.end()) {
            return optional_2::from_value_2(it.arrow().second);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn constraints(&self) -> Ptr<vector<TypeConstraint, allocator<TypeConstraint>>>
    where
        Self: GenericParameters,
    {
        if !self.constraints.to_bool() {
            {
                rt::temp!(t, vector<TypeConstraint, allocator<TypeConstraint>>);
                self.constraints.assign_value({
                    rt::ok!(compute_constraints(
                        t.p(),
                        self.parent_scope(),
                        <Self as GenericParameters>::generic_parameters(self)
                    ));
                    t.live()
                });
            }
        }
        self.constraints.deref_mut()
    }
}

pub static GENERIC_DECLARABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17GenericDeclarableIPKNS1_4TypeEPNS1_22GenericTypeDeclarationEEE",
        DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static GENERIC_DECLARABLE_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17GenericDeclarableIPNS1_8CallableEPNS1_26GenericCallableDeclarationEEE",
        DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarableVtable<SpecializationType, DeclarationType> {
    pub destroy: unsafe fn(*mut GenericDeclarable<SpecializationType, DeclarationType>),
    pub delete: unsafe fn(*mut GenericDeclarable<SpecializationType, DeclarationType>),
    pub type_name: unsafe fn(*const GenericDeclarable<SpecializationType, DeclarationType>) -> *const i8,
    pub _of: PhantomData<SpecializationType>,
}

impl rt::Destroy for GenericDeclarable<Ptr<Type>, Ptr<GenericTypeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarable<Ptr<Type>, Ptr<GenericTypeDeclaration>>) {
        GenericDeclarable::<Ptr<Type>, Ptr<GenericTypeDeclaration>>::destroy(&*this)
    }
}

pub static GENERIC_DECLARABLE_TYPE_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarableVtable<Ptr<Type>, Ptr<GenericTypeDeclaration>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: GenericDeclarableVtable::<Ptr<Type>, Ptr<GenericTypeDeclaration>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { Ptr::new(p0 as *mut Declarable).type_name().raw() as *const i8 },
        _of: PhantomData,
    },
},));

impl rt::Destroy for GenericDeclarable<Ptr<Callable>, Ptr<GenericCallableDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarable<Ptr<Callable>, Ptr<GenericCallableDeclaration>>) {
        GenericDeclarable::<Ptr<Callable>, Ptr<GenericCallableDeclaration>>::destroy(&*this)
    }
}

pub static GENERIC_DECLARABLE_CALLABLE_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarableVtable<Ptr<Callable>, Ptr<GenericCallableDeclaration>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_DECLARABLE_2_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: GenericDeclarableVtable::<Ptr<Callable>, Ptr<GenericCallableDeclaration>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { Ptr::new(p0 as *mut Declarable).type_name().raw() as *const i8 },
        _of: PhantomData,
    },
},));

rt::forward!(GenericDeclarable<Ptr<Type>, Ptr<GenericTypeDeclaration>> as GenericParameters: generic_parameters(&self) -> Ptr<crate::lib::vector::GenericParameters> = Self::generic_parameters);
rt::forward!(GenericDeclarable<Ptr<Callable>, Ptr<GenericCallableDeclaration>> as GenericParameters: generic_parameters(&self) -> Ptr<crate::lib::vector::GenericParameters> = Self::generic_parameters);

pub trait GenericParameters: Sized {
    unsafe fn generic_parameters(&self) -> Ptr<crate::lib::vector::GenericParameters>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallable {
    pub base: GenericDeclarable<Ptr<Callable>, Ptr<GenericCallableDeclaration>>,
}

rt::derives!(GenericCallable, base: GenericDeclarable<Ptr<Callable>, Ptr<GenericCallableDeclaration>>);

impl GenericCallable {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GenericCallableVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { GenericDeclarable::<Ptr<Callable>, Ptr<GenericCallableDeclaration>>::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_generic_callable() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"generic_callable".p() }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, generic_declaration: Ptr<GenericCallableDeclaration>) {
        GenericDeclarable::<Ptr<Callable>, Ptr<GenericCallableDeclaration>>::construct(
            self,
            DeclarableKind::GenericCallable,
            name,
            generic_declaration,
        );
        self.m().vptr = Ptr::new(rt::table!(GENERIC_CALLABLE_VTABLE));
    }
}

pub static GENERIC_CALLABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15GenericCallableE",
        GENERIC_DECLARABLE_2_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallableVtable {
    pub destroy: unsafe fn(*mut GenericCallable),
    pub delete: unsafe fn(*mut GenericCallable),
    pub type_name: unsafe fn(*const GenericCallable) -> *const i8,
}

pub static GENERIC_CALLABLE_VTABLE: rt::Const<(rt::VTable<GenericCallableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_CALLABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: GenericCallableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
    },
},));

rt::forward!(GenericCallable as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<GenericCallable> = Self::dynamic_cast);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericType {
    pub base: GenericDeclarable<Ptr<Type>, Ptr<GenericTypeDeclaration>>,
}

rt::derives!(GenericType, base: GenericDeclarable<Ptr<Type>, Ptr<GenericTypeDeclaration>>);

impl GenericType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GenericTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { GenericDeclarable::<Ptr<Type>, Ptr<GenericTypeDeclaration>>::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_generic_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"generic_type".p() }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, generic_declaration: Ptr<GenericTypeDeclaration>) {
        GenericDeclarable::<Ptr<Type>, Ptr<GenericTypeDeclaration>>::construct(
            self,
            DeclarableKind::GenericType,
            name,
            generic_declaration,
        );
        self.m().vptr = Ptr::new(rt::table!(GENERIC_TYPE_VTABLE));
    }
}

pub static GENERIC_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque11GenericTypeE",
        GENERIC_DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeVtable {
    pub destroy: unsafe fn(*mut GenericType),
    pub delete: unsafe fn(*mut GenericType),
    pub type_name: unsafe fn(*const GenericType) -> *const i8,
}

pub static GENERIC_TYPE_VTABLE: rt::Const<(rt::VTable<GenericTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: GenericTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
    },
},));

rt::forward!(GenericType as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<GenericType> = Self::dynamic_cast);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAlias {
    pub vptr: Ptr<rt::Table>,
    pub kind: DeclarableKind,
    pub parent_scope: Ptr<Scope>,
    pub position: SourcePosition,
    pub identifier_position: SourcePosition,
    pub is_user_defined: bool,
    pub being_resolved: bool,
    pub delayed: optional_2<Ptr<TypeDeclaration>>,
    pub type_: optional_2<Ptr<Type>>,
    pub redeclaration: bool,
    pub declaration_position: SourcePosition,
}

impl TypeAlias {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypeAliasVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Declarable::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_type_alias() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<Declarable>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn type_name(&self) -> Ptr<i8> { c"type_alias".p() }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<Type> {
        if self.type_.to_bool() {
            return *self.type_.deref_mut();
        }
        rt::ok!(self.resolve())
    }

    #[inline]
    pub unsafe fn is_redeclaration(&self) -> bool { self.redeclaration }

    #[inline]
    pub unsafe fn get_declaration_position(&self) -> SourcePosition { self.declaration_position }

    #[inline]
    pub unsafe fn construct(&self, type_: Ptr<Type>, redeclaration: bool, declaration_position: SourcePosition) {
        *self.p().cast::<Declarable>().m() = Declarable::new(DeclarableKind::TypeAlias);

        self.m().vptr = Ptr::new(rt::table!(TYPE_ALIAS_VTABLE));
        self.m().being_resolved = false;
        self.m().delayed = optional_2::<Ptr<TypeDeclaration>>::new();
        self.m().type_ = optional_2::from_value_2(type_);
        self.m().redeclaration = redeclaration;
        self.m().declaration_position = declaration_position;
    }

    #[inline]
    pub unsafe fn construct_type_declaration(
        &self,
        type_: Ptr<TypeDeclaration>,
        redeclaration: bool,
        declaration_position: SourcePosition,
    ) {
        *self.p().cast::<Declarable>().m() = Declarable::new(DeclarableKind::TypeAlias);

        self.m().vptr = Ptr::new(rt::table!(TYPE_ALIAS_VTABLE));
        self.m().being_resolved = false;
        self.m().delayed = optional_2::from_value_2(type_);
        self.m().type_ = optional_2::<Ptr<Type>>::new();
        self.m().redeclaration = redeclaration;
        self.m().declaration_position = declaration_position;
    }
}

pub static TYPE_ALIAS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque9TypeAliasE", DECLARABLE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasVtable {
    pub destroy: unsafe fn(*mut TypeAlias),
    pub delete: unsafe fn(*mut TypeAlias),
    pub type_name: unsafe fn(*const TypeAlias) -> *const i8,
}

pub static TYPE_ALIAS_VTABLE: rt::Const<(rt::VTable<TypeAliasVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_ALIAS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TypeAliasVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_name: |p0| unsafe { (*p0).type_name().raw() as *const i8 },
    },
},));

rt::derives!(TypeAlias as Declarable);

rt::forward!(TypeAlias as DynamicCast: dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<TypeAlias> = Self::dynamic_cast);

impl QualifiedName {
    pub unsafe fn parse(ret: Ptr<Self>, mut qualified_name: string_view) {
        rt::scoped!(vector<string, allocator<string>>, qualifications = vector::<string, allocator<string>>::new());
        loop {
            let namespace_delimiter_index: usize = qualified_name.find_str(c"::".p(), 0);
            if namespace_delimiter_index == usize::MAX {
                break;
            }
            qualifications
                .emplace_back_string_allocator(Ptr::to(&mut qualified_name.substr(0, namespace_delimiter_index)));
            qualified_name = qualified_name.substr(namespace_delimiter_index.wrapping_add(2), usize::MAX);
        }
        *ret.m() = {
            Self::with_namespace_qualification(
                Ptr::to(&mut rt::scoped(vector::new_move(qualifications.p())).0),
                Ptr::to(&mut rt::scoped(string::with_string_view(qualified_name, rt::zeroed!(allocator<i8>))).0),
            )
        };
    }
}

pub unsafe fn print_qualified_name(os: Ptr<ostream>, name: Ptr<QualifiedName>) -> Ptr<ostream> {
    for qualifier in rt::each(name.namespace_qualification.begin().__i, name.namespace_qualification.end().__i) {
        print_str(print_string(os, qualifier), c"::".p());
    }
    print_string(os, name.name.p())
}

pub unsafe fn print_callable(os: Ptr<ostream>, m: Ptr<Callable>) -> Ptr<ostream> {
    print_str(print_string(print_str(os, c"callable ".p()), m.readable_name()), c"(".p());
    if m.signature().implicit_count != 0 {
        print_str(os, c"implicit ".p());
        rt::scoped!(
            TypeVector,
            implicit_parameter_types = TypeVector::with_first_first_type(
                m.signature().parameter_types.types.begin(),
                m.signature().parameter_types.types.begin().add(m.signature().implicit_count as isize)
            )
        );
        print_str(rt::ok!(print_type_vector(os, implicit_parameter_types.p())), c")(".p());
        rt::scoped!(
            TypeVector,
            explicit_parameter_types = TypeVector::with_first_first_type(
                m.signature().parameter_types.types.begin().add(m.signature().implicit_count as isize),
                m.signature().parameter_types.types.end()
            )
        );
        rt::ok!(print_type_vector(os, explicit_parameter_types.p()));
    } else {
        rt::ok!(print_parameter_types(os, m.signature().parameter_types.p()));
    }
    rt::ok!(print_type(print_str(os, c"): ".p()), m.signature().return_type));
    os
}

rt::forward!(Ptr<ostream> as OpShl<Callable>: op_shl(os: Self, m: Ptr<Callable>) -> Self = print_callable);

pub unsafe fn print_builtin(os: Ptr<ostream>, b: Ptr<Builtin>) -> Ptr<ostream> {
    print_parameter_types(
        print_string(
            print_str(print_type(print_str(os, c"builtin ".p()), b.signature().return_type), c" ".p()),
            b.readable_name(),
        ),
        b.signature().parameter_types.p(),
    );
    os
}

pub unsafe fn print_runtime_function(os: Ptr<ostream>, b: Ptr<RuntimeFunction>) -> Ptr<ostream> {
    print_parameter_types(
        print_string(
            print_str(print_type(print_str(os, c"runtime function ".p()), b.signature().return_type), c" ".p()),
            b.readable_name(),
        ),
        b.signature().parameter_types.p(),
    );
    os
}

pub unsafe fn print_generic_callable(os: Ptr<ostream>, g: Ptr<GenericCallable>) -> Ptr<ostream> {
    print_str(print_string(print_str(os, c"generic ".p()), g.name()), c"<".p());
    print_comma_separated_list_with_transform(
        os,
        g.generic_parameters(),
        Ptr::to(&mut PrintGenericCallableClosure { _empty: 0 }),
    );
    print_str(os, c">".p());
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintGenericCallableClosure {
    pub _empty: u8,
}

impl PrintGenericCallableClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, identifier: Ptr<GenericParameter>) {
        *ret.m() = string::new_copy(identifier.name.value.p());
    }
}

impl SpecializationRequester {
    pub unsafe fn construct(&self, position: SourcePosition, mut s: Ptr<Scope>, name: Ptr<string>) {
        self.m().position = position;
        self.m().name = string::new_move(name);

        // Skip scopes that are not related to template specializations, they might be
        // stack-allocated and not live for long enough.
        while !s.is_null() && s.get_specialization_requester().is_none() {
            s = s.parent_scope();
        }
        self.m().scope = s;
    }
}

impl Scope {
    pub unsafe fn lookup(
        &self,
        ret: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
        name: Ptr<QualifiedName>,
    ) {
        if !name.namespace_qualification.empty() && name.namespace_qualification.index(0).empty() {
            {
                rt::temp!(t, QualifiedName);
                rt::ok!(GlobalContext::get_default_namespace().lookup(ret, {
                    name.drop_first_namespace_qualification(t.p());
                    t.live()
                }));
            }
            return;
        }
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        if !self.parent_scope().is_null() {
            {
                rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
                ret.assign_move_move_2({
                    rt::ok!(self.parent_scope().lookup(t.p(), name));
                    t.live()
                });
            }
        }
        {
            let mut range = rt::room!(vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            rt::ok!(self.lookup_shallow(range.p(), name));
            let _range = rt::guard(range.p());
            for declarable in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                ret.push_back_copy_4(declarable);
            }
        }
        core::mem::forget(_result);
    }
}

impl TypeConstraint {
    pub unsafe fn is_violated(&self, ret: Ptr<OptionalStringBasicString>, type_: Ptr<Type>) {
        if self.upper_bound.to_bool() && !type_.dyn_is_subtype_of(*self.upper_bound.deref()) {
            if type_.is_top_type() {
                *ret.m() = {
                    rt::temp!(t, string);
                    OptionalStringBasicString::from_value_3({
                        TopType::cast(type_.cast()).reason(t.p());
                        t.live()
                    })
                };
                return;
            } else {
                *ret.m() = {
                    rt::temp!(t, string);
                    OptionalStringBasicString::from_value({
                        rt::ok!(to_string_type_type_type::<10, 21>(
                            t.p(),
                            Ptr::new(rt::literal(b"expected \0")),
                            type_,
                            Ptr::new(rt::literal(b" to be a subtype of \0")),
                            *self.upper_bound.deref()
                        ));
                        t.live()
                    })
                };
                return;
            }
        }
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
    }
}

pub unsafe fn find_constraint_violation(
    ret: Ptr<OptionalStringBasicString>,
    types: Ptr<TypeVector>,
    constraints: Ptr<vector<TypeConstraint, allocator<TypeConstraint>>>,
) {
    // DCHECK_EQ(constraints.size(), types.size());
    let mut i: usize = 0;
    while i < types.size() {
        {
            rt::local!(violation, OptionalStringBasicString);
            rt::ok!(constraints.index(i).is_violated(violation, *types.index(i)));
            let _violation = rt::guard(violation);
            if violation.to_bool() {
                *ret.m() = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    OptionalStringBasicString::from_value({
                        add_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"Could not instantiate generic, ".p(), (*violation).deref_mut());
                                t.live()
                            },
                            c".".p(),
                        );
                        t_2.live()
                    })
                };
                return;
            }
        }
        i += 1;
    }
    *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

pub unsafe fn compute_constraints(
    ret: Ptr<vector<TypeConstraint, allocator<TypeConstraint>>>,
    scope: Ptr<Scope>,
    parameters: Ptr<crate::lib::vector::GenericParameters>,
) {
    rt::local!(scope_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
    scope_scope.construct_3(scope);
    let _scope_scope = rt::guard(scope_scope);
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    for parameter in rt::each(parameters.begin().__i, parameters.end().__i) {
        if parameter.constraint.to_bool() {
            ret.push_back_move_4(TypeConstraint::subtype_constraint(rt::ok!(TypeVisitor::compute_type(
                *parameter.constraint.deref()
            ))));
        } else {
            ret.push_back_move_4(TypeConstraint::unconstrained());
        }
    }
    core::mem::forget(_result);
}

impl GenericCallable {
    pub unsafe fn infer_specialization_types(
        &self,
        ret: Ptr<TypeArgumentInference>,
        explicit_specialization_types: Ptr<TypeVector>,
        arguments: Ptr<VectorTypePtr>,
    ) {
        let parameters = self.declaration().parameters.types.p();
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        generic_scope.construct_3(self.parent_scope());
        let _generic_scope = rt::guard(generic_scope);
        rt::ok!(ret.construct(self.generic_parameters(), explicit_specialization_types, parameters, arguments));
        let _inference = rt::guard(ret);
        if !ret.has_failed() {
            {
                rt::local!(violation, OptionalStringBasicString);
                {
                    rt::temp!(t, TypeVector);
                    rt::ok!(find_constraint_violation(
                        violation,
                        {
                            ret.get_result(t.p());
                            t.live()
                        },
                        rt::ok!(self.constraints())
                    ));
                }
                let _violation = rt::guard(violation);
                if violation.to_bool() {
                    ret.fail(Ptr::to(&mut rt::scoped(string::new_copy((*violation).deref_mut())).0));
                }
            }
        }
        core::mem::forget(_inference);
    }

    pub unsafe fn callable_body(&self) -> optional_2<Ptr<Statement>> {
        let macro_decl: Ptr<TorqueMacroDeclaration> = TorqueMacroDeclaration::dynamic_cast(self.declaration().cast());
        if !macro_decl.is_null() {
            macro_decl.body
        } else {
            let builtin_decl: Ptr<TorqueBuiltinDeclaration> =
                TorqueBuiltinDeclaration::dynamic_cast(self.declaration().cast());
            if !builtin_decl.is_null() {
                builtin_decl.body
            } else {
                optional_2::<Ptr<Statement>>::from_nullopt_t(NULLOPT)
            }
        }
    }
}

impl Namespace {
    pub unsafe fn is_default_namespace(&self) -> bool { self.p() == GlobalContext::get_default_namespace() }

    pub unsafe fn is_test_namespace(&self) -> bool { eq_str(self.name(), *TEST_NAMESPACE_NAME.p()) }
}

impl TypeAlias {
    pub unsafe fn resolve(&self) -> Ptr<Type> {
        if !self.type_.to_bool() {
            rt::local!(scope_activator, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
            scope_activator.construct_3(self.parent_scope());
            let _scope_activator = rt::guard(scope_activator);
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            position_activator.construct(Ptr::to(&mut self.position()));
            let _position_activator = rt::guard(position_activator);
            let decl = *self.delayed.deref_mut();
            if self.being_resolved {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                print_str(
                    print_string(
                        print_str(
                            s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"Cannot create type ".p(),
                        ),
                        decl.name.value.p(),
                    ),
                    c" due to circular dependencies.".p(),
                );
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            s.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            self.m().type_ = optional_2::<Ptr<Type>>::from_value(rt::ok!(TypeVisitor::compute_type_type_declaration(
                decl,
                Ptr::to(&mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0),
                Ptr::null()
            )));
        }
        *self.type_.deref_mut()
    }
}
