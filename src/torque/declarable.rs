// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarable.cc, src/torque/declarable.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{Construct, __hash_const_iterator, __hash_node, __hash_node_destructor};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::optional::{
    NULLOPT, New_6, OptionalGenericType, OptionalMoveBaseTypeConstraint, OptionalMoveBaseVisitResult,
    OptionalStringBasicString, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple;
use crate::lib::unordered_map::{
    UnorderedMapCallable, UnorderedMapDeclarable, UnorderedMapType, __hash_map_const_iterator, eq_hash_const_iterator,
    unordered_map,
};
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorDeclarablePtrAllocator, VectorGenericParameter, VectorIdentifier_2, VectorLabelDeclaration,
    VectorStringAllocator, VectorTypeConstraint, VectorTypePtrAllocator, VectorTypePtrOptionalAllocator,
};
use crate::opaque::__hash_value_type;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashing::hash;
use crate::src::torque::ast::{
    AstNode, CallableDeclaration, Expression, GenericCallableDeclaration, GenericParameter, GenericTypeDeclaration,
    Identifier, Statement, TorqueBuiltinDeclaration, TorqueMacroDeclaration, TypeDeclaration, TypeExpression,
};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AggregateType, Signature, TopType, Type, TypeBase, TypeVtable, VisitResult, print_parameter_types, print_type,
    print_type_ptr,
};
use crate::src::torque::utils::{
    MessageBuilder, TEST_NAMESPACE_NAME, error, print_comma_separated_list_list, report_error, report_error_i8_4,
    to_string_type_type_type,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QualifiedName {
    pub namespace_qualification: VectorStringAllocator,
    pub name: basic_string<i8>,
}

impl QualifiedName {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        VectorStringAllocator::destroy_8(&raw mut (*this).namespace_qualification);
    }

    #[inline]
    pub unsafe fn construct_with_namespace_qualification(
        this: *mut Self,
        namespace_qualification: *mut VectorStringAllocator,
        name: *mut basic_string<i8>,
    ) {
        (*this).namespace_qualification = VectorStringAllocator::new_move(namespace_qualification);

        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>) {
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            Self::construct_with_namespace_qualification(
                this,
                {
                    *t.p() = VectorStringAllocator::new();
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), name);
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn has_namespace_qualification(this: *const Self) -> bool {
        !VectorStringAllocator::empty(&raw const (*this).namespace_qualification)
    }

    #[inline]
    pub unsafe fn drop_first_namespace_qualification(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            Self::construct_with_namespace_qualification(
                ret,
                {
                    VectorStringAllocator::construct_with_first_first_string_ptr___wrap_iter(
                        t.p(),
                        VectorStringAllocator::begin_const(&raw const (*this).namespace_qualification).add(1),
                        VectorStringAllocator::end_const(&raw const (*this).namespace_qualification),
                    );
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*this).name);
                    t_2.live()
                },
            );
        }
    }
}

impl rt::Destroy for QualifiedName {
    #[inline(always)]
    unsafe fn destroy(this: *mut QualifiedName) { QualifiedName::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declarable {
    pub vptr: *const rt::Table,
    pub kind: DeclarableKind,
    pub parent_scope: *mut Scope,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn kind(this: *const Self) -> DeclarableKind { (*this).kind }

    #[inline]
    pub unsafe fn is_namespace(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::Namespace) }

    #[inline]
    pub unsafe fn is_macro(this: *const Self) -> bool { Self::is_torque_macro(this) || Self::is_extern_macro(this) }

    #[inline]
    pub unsafe fn is_torque_macro(this: *const Self) -> bool {
        matches!(Self::kind(this), DeclarableKind::TorqueMacro) || Self::is_method(this)
    }

    #[inline]
    pub unsafe fn is_method(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::Method) }

    #[inline]
    pub unsafe fn is_extern_macro(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::ExternMacro) }

    #[inline]
    pub unsafe fn is_intrinsic(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::Intrinsic) }

    #[inline]
    pub unsafe fn is_builtin(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::Builtin) }

    #[inline]
    pub unsafe fn is_runtime_function(this: *const Self) -> bool {
        matches!(Self::kind(this), DeclarableKind::RuntimeFunction)
    }

    #[inline]
    pub unsafe fn is_generic_callable(this: *const Self) -> bool {
        matches!(Self::kind(this), DeclarableKind::GenericCallable)
    }

    #[inline]
    pub unsafe fn is_generic_type(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::GenericType) }

    #[inline]
    pub unsafe fn is_type_alias(this: *const Self) -> bool { matches!(Self::kind(this), DeclarableKind::TypeAlias) }

    #[inline]
    pub unsafe fn is_extern_constant(this: *const Self) -> bool {
        matches!(Self::kind(this), DeclarableKind::ExternConstant)
    }

    #[inline]
    pub unsafe fn is_namespace_constant(this: *const Self) -> bool {
        matches!(Self::kind(this), DeclarableKind::NamespaceConstant)
    }

    #[inline]
    pub unsafe fn is_value(this: *const Self) -> bool {
        Self::is_extern_constant(this) || Self::is_namespace_constant(this)
    }

    #[inline]
    pub unsafe fn is_scope(this: *const Self) -> bool { Self::is_namespace(this) || Self::is_callable(this) }

    #[inline]
    pub unsafe fn is_callable(this: *const Self) -> bool {
        Self::is_macro(this)
            || Self::is_builtin(this)
            || Self::is_runtime_function(this)
            || Self::is_intrinsic(this)
            || Self::is_method(this)
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"<<unknown>>".as_ptr() }

    #[inline]
    pub unsafe fn parent_scope(this: *const Self) -> *mut Scope { (*this).parent_scope }

    /// The SourcePosition of the whole declarable. For example, for a macro
    /// this will encompass not only the signature, but also the body.
    #[inline]
    pub unsafe fn position(this: *const Self) -> SourcePosition { (*this).position }

    #[inline]
    pub unsafe fn set_position(this: *mut Self, position: *const SourcePosition) { (*this).position = *position; }

    /// The SourcePosition of the identifying name of the declarable. For example,
    /// for a macro this will be the SourcePosition of the name.
    /// Note that this SourcePosition might not make sense for all kinds of
    /// declarables, in that case, the default SourcePosition is returned.
    #[inline]
    pub unsafe fn identifier_position(this: *const Self) -> SourcePosition {
        if (*this).identifier_position.source.is_valid() { (*this).identifier_position } else { (*this).position }
    }

    #[inline]
    pub unsafe fn set_identifier_position(this: *mut Self, position: *const SourcePosition) {
        (*this).identifier_position = *position;
    }

    #[inline]
    pub unsafe fn is_user_defined(this: *const Self) -> bool { (*this).is_user_defined }

    #[inline]
    pub unsafe fn set_is_user_defined(this: *mut Self, is_user_defined: bool) {
        (*this).is_user_defined = is_user_defined;
    }

    #[inline]
    pub unsafe fn new(kind: DeclarableKind) -> Self {
        Self {
            vptr: &raw const DECLARABLE_VTABLE.0.0.slots as *const rt::Table,
            kind,
            parent_scope: *ContextualVariable::<CurrentScope, *mut Scope>::get(),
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
    unsafe fn destroy(this: *mut Declarable) { Declarable::destroy(this) }
}

pub static DECLARABLE_VTABLE: rt::Const<(rt::VTable<DeclarableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DECLARABLE_TYPE_INFO.p(),
    slots: DeclarableVtable {
        destroy: Declarable::destroy,
        delete: |p0| unsafe {
            Declarable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Declarable::type_name,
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
    pub scope: *mut Scope,
    /// The name of the specialization.
    pub name: basic_string<i8>,
}

impl SpecializationRequester {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).position = (*p1).position;
        (*this).scope = (*p1).scope;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, &raw const (*p1).name);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position = (*p1).position;
        (*this).scope = (*p1).scope;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).name, &raw const (*p1).name);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn none(ret: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            Self::construct(ret, SourcePosition::invalid(), std::ptr::null_mut::<Scope>(), {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn is_none(this: *const Self) -> bool {
        SourcePosition::eq(&raw const (*this).position, &SourcePosition::invalid())
            && (*this).scope.is_null()
            && eq_str(&raw const (*this).name, rt::EMPTY.as_ptr())
    }
}

impl rt::Destroy for SpecializationRequester {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationRequester) { SpecializationRequester::destroy(this) }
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

impl Scope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SCOPE_VTABLE.0.0.slots as *const rt::Table;
        SpecializationRequester::destroy(&raw mut (*this).requester);
        UnorderedMapDeclarable::destroy_declarable(&raw mut (*this).declarations);
        Declarable::destroy(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_scope(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"scope".as_ptr() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, kind: DeclarableKind) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = &raw const SCOPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).declarations = UnorderedMapDeclarable::new();

        SpecializationRequester::none(&raw mut (*this).requester);
    }

    #[inline]
    pub unsafe fn lookup_shallow(ret: *mut VectorDeclarablePtrAllocator, this: *mut Self, name: *const QualifiedName) {
        if !QualifiedName::has_namespace_qualification(name) {
            VectorDeclarablePtrAllocator::construct_copy_2(
                ret,
                UnorderedMapDeclarable::index_string(&raw mut (*this).declarations, &raw const (*name).name),
            );
            return;
        }
        let mut child: *mut Self = std::ptr::null_mut::<Self>();
        let range: *mut VectorDeclarablePtrAllocator = UnorderedMapDeclarable::index_string(
            &raw mut (*this).declarations,
            VectorStringAllocator::front_const(&raw const (*name).namespace_qualification),
        );
        for declarable in
            rt::values(VectorDeclarablePtrAllocator::begin(range).__i, VectorDeclarablePtrAllocator::end(range).__i)
        {
            let scope: *mut Self = Self::dynamic_cast(declarable);
            if !scope.is_null() {
                if !child.is_null() {
                    {
                        report_error_i8_4::<30, *const basic_string<i8>, *const basic_string<i8>>(
                            rt::literal(b"ambiguous reference to scope \0"),
                            VectorStringAllocator::front_const(&raw const (*name).namespace_qualification),
                        );
                        return rt::nothing();
                    };
                }
                child = scope;
            }
        }
        if child.is_null() {
            *ret = VectorDeclarablePtrAllocator::new();
            return;
        }
        {
            rt::temp!(t, QualifiedName);
            rt::ok!(Self::lookup_shallow(ret, child, {
                QualifiedName::drop_first_namespace_qualification(t.p(), name);
                t.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn add_declarable<T: Copy>(
        this: *mut Self,
        name: *const basic_string<i8>,
        declarable: *mut T,
    ) -> *mut T {
        VectorDeclarablePtrAllocator::push_back_move_move_5(
            UnorderedMapDeclarable::index_string(&raw mut (*this).declarations, name),
            declarable as *mut Declarable,
        );
        declarable
    }

    #[inline]
    pub unsafe fn get_specialization_requester(this: *const Self) -> *const SpecializationRequester {
        &raw const (*this).requester
    }

    #[inline]
    pub unsafe fn set_specialization_requester(this: *mut Self, requester: *const SpecializationRequester) {
        SpecializationRequester::assign(&raw mut (*this).requester, requester);
    }
}

pub static SCOPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque5ScopeE", DECLARABLE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeVtable {
    pub destroy: unsafe fn(*mut Scope),
    pub delete: unsafe fn(*mut Scope),
    pub type_name: unsafe fn(*const Scope) -> *const i8,
}

impl rt::Destroy for Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scope) { Scope::destroy(this) }
}

pub static SCOPE_VTABLE: rt::Const<(rt::VTable<ScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: SCOPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ScopeVtable {
        destroy: Scope::destroy,
        delete: |p0| unsafe {
            Scope::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Scope::type_name,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Namespace {
    pub base: Scope,
    pub name: basic_string<i8>,
}

impl Namespace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const NAMESPACE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        Scope::destroy(this as *mut Scope);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_namespace(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"namespace".as_ptr() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const basic_string<i8>) {
        Scope::construct(this as *mut Scope, DeclarableKind::Namespace);

        (*this).base.base.vptr = &raw const NAMESPACE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name }
}

pub static NAMESPACE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9NamespaceE",
    SCOPE_TYPE_INFO.p() as *const rt::TypeInfo,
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
    unsafe fn destroy(this: *mut Namespace) { Namespace::destroy(this) }
}

pub static NAMESPACE_VTABLE: rt::Const<(rt::VTable<NamespaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NAMESPACE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: NamespaceVtable {
        destroy: Namespace::destroy,
        delete: |p0| unsafe {
            Namespace::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Namespace::type_name,
    },
},));

pub trait DynamicCast: Sized {
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self;
}

impl DynamicCast for Namespace {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { Namespace::dynamic_cast(declarable) }
}

impl ConstructCopy<*const basic_string<i8>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Namespace {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, name: *const basic_string<i8>) { Namespace::construct(this, name) }
}

#[inline]
pub unsafe fn current_namespace() -> *mut Namespace {
    let mut scope = *ContextualVariable::<CurrentScope, *mut Scope>::get();
    loop {
        let n: *mut Namespace = Namespace::dynamic_cast(scope as *mut Declarable);
        if !n.is_null() {
            return n;
        }
        scope = Declarable::parent_scope(scope as *const Declarable);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Declarable,
    pub type_: *const Type,
    pub name: *mut Identifier,
    pub value: optional_2<VisitResult, OptionalMoveBaseVisitResult>,
}

impl Value {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const VALUE_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::destroy(&raw mut (*this).value);
        Declarable::destroy(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_value(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"value".as_ptr() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const Identifier { (*this).name }

    #[inline]
    pub unsafe fn is_const(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn value(ret: *mut VisitResult, this: *const Self) {
        VisitResult::construct_copy(
            ret,
            optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_3(&raw const (*this).value),
        );
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type { (*this).type_ }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *mut VisitResult) {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_ref_3(&raw mut (*this).value, value);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, kind: DeclarableKind, type_: *const Type, name: *mut Identifier) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = &raw const VALUE_VTABLE.0.0.slots as *const rt::Table;
        (*this).type_ = type_;
        (*this).name = name;
        (*this).value = optional_2::<VisitResult, OptionalMoveBaseVisitResult>::new();
    }
}

pub static VALUE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque5ValueE", DECLARABLE_TYPE_INFO.p()));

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
    unsafe fn destroy(this: *mut Value) { Value::destroy(this) }
}

pub static VALUE_VTABLE: rt::Const<(rt::VTable<ValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: VALUE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ValueVtable {
        destroy: Value::destroy,
        delete: |p0| unsafe {
            Value::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Value::type_name,
        is_const: Value::is_const,
    },
},));

impl DynamicCast for Value {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { Value::dynamic_cast(declarable) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstant {
    pub base: Value,
    pub external_name: basic_string<i8>,
    pub body: *mut Expression,
}

impl NamespaceConstant {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const NAMESPACE_CONSTANT_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).external_name);
        Value::destroy(this as *mut Value);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_namespace_constant(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"constant".as_ptr() }

    #[inline]
    pub unsafe fn external_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).external_name }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Expression { (*this).body }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        constant_name: *mut Identifier,
        external_name: *mut basic_string<i8>,
        type_: *const Type,
        body: *mut Expression,
    ) {
        Value::construct(this as *mut Value, DeclarableKind::NamespaceConstant, type_, constant_name);

        (*this).base.base.vptr = &raw const NAMESPACE_CONSTANT_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).external_name, external_name);
        (*this).body = body;
    }
}

pub static NAMESPACE_CONSTANT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17NamespaceConstantE", VALUE_TYPE_INFO.p() as *const rt::TypeInfo),
);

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
        type_info: NAMESPACE_CONSTANT_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NamespaceConstantVtable {
            destroy: NamespaceConstant::destroy,
            delete: |p0| unsafe {
                NamespaceConstant::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_name: NamespaceConstant::type_name,
            is_const: |p0| unsafe { Value::is_const(p0 as *const Value) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstant {
    pub base: Value,
}

impl ExternConstant {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Value::destroy(this as *mut Value); }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"constant".as_ptr() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut Identifier, type_: *const Type, value: *mut basic_string<i8>) {
        Value::construct(this as *mut Value, DeclarableKind::ExternConstant, type_, name);

        (*this).base.base.vptr = &raw const EXTERN_CONSTANT_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t, VisitResult);
            Value::set_value(this as *mut Value, {
                VisitResult::construct(t.p(), type_, value);
                t.live()
            });
        }
    }
}

pub static EXTERN_CONSTANT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14ExternConstantE", VALUE_TYPE_INFO.p() as *const rt::TypeInfo),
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
    type_info: EXTERN_CONSTANT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ExternConstantVtable {
        destroy: ExternConstant::destroy,
        delete: |p0| unsafe {
            ExternConstant::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: ExternConstant::type_name,
        is_const: |p0| unsafe { Value::is_const(p0 as *const Value) },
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
    pub const fn output_type(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable {
    pub base: Scope,
    pub external_name: basic_string<i8>,
    pub readable_name: basic_string<i8>,
    pub signature: Signature,
    pub returns: usize,
    pub body: optional<*mut Statement>,
}

impl Callable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CALLABLE_VTABLE.0.0.slots as *const rt::Table;
        Signature::destroy(&raw mut (*this).signature);
        <basic_string<i8>>::destroy(&raw mut (*this).readable_name);
        <basic_string<i8>>::destroy(&raw mut (*this).external_name);
        Scope::destroy(this as *mut Scope);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_callable(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"callable".as_ptr() }

    #[inline]
    pub unsafe fn external_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).external_name }

    #[inline]
    pub unsafe fn readable_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).readable_name }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const Signature { &raw const (*this).signature }

    #[inline]
    pub unsafe fn is_transitioning(this: *const Self) -> bool { (*Self::signature(this)).transitioning }

    #[inline]
    pub unsafe fn parameter_names(this: *const Self) -> *const VectorIdentifier_2 {
        &raw const (*this).signature.parameter_names
    }

    #[inline]
    pub unsafe fn has_return_value(this: *const Self) -> bool { !Type::is_void_or_never((*this).signature.return_type) }

    #[inline]
    pub unsafe fn increment_returns(this: *mut Self) { (*this).returns = (*this).returns.wrapping_add(1); }

    #[inline]
    pub unsafe fn has_returns(this: *const Self) -> bool { (*this).returns != 0 }

    #[inline]
    pub unsafe fn body(this: *const Self) -> optional<*mut Statement> { (*this).body }

    #[inline]
    pub unsafe fn is_external(this: *const Self) -> bool { !(*this).body.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn should_be_inlined(this: *const Self, output_type: OutputType) -> bool { false }

    #[inline]
    pub unsafe fn should_generate_external_code(this: *const Self, output_type: OutputType) -> bool {
        !((**(this as *const *const CallableVtable)).should_be_inlined)(this, output_type as i32)
    }

    #[inline]
    pub unsafe fn prefix_name_for_cc_output(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        add_str(ret, c"TqRuntime".as_ptr(), name);
    }

    #[inline]
    pub unsafe fn prefix_name_for_cc_debug_output(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        add_str(ret, c"TqDebug".as_ptr(), name);
    }

    /// Name to use in runtime C++ code.
    #[inline]
    pub unsafe fn cc_name(ret: *mut basic_string<i8>, this: *const Self) {
        Self::prefix_name_for_cc_output(ret, Self::external_name(this));
    }

    /// Name to use in debug C++ code.
    #[inline]
    pub unsafe fn cc_debug_name(ret: *mut basic_string<i8>, this: *const Self) {
        Self::prefix_name_for_cc_debug_output(ret, Self::external_name(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        signature: *mut Signature,
        body: optional<*mut Statement>,
    ) {
        Scope::construct(this as *mut Scope, kind);

        (*this).base.base.vptr = &raw const CALLABLE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).external_name, external_name);

        <basic_string<i8>>::construct_move(&raw mut (*this).readable_name, readable_name);

        Signature::construct_move(&raw mut (*this).signature, signature);
        (*this).returns = 0;
        (*this).body = body;
    }
}

pub static CALLABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque8CallableE",
    SCOPE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableVtable {
    pub destroy: unsafe fn(*mut Callable),
    pub delete: unsafe fn(*mut Callable),
    pub type_name: unsafe fn(*const Callable) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Callable, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const Callable),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const Callable),
}

impl rt::Destroy for Callable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Callable) { Callable::destroy(this) }
}

pub static CALLABLE_VTABLE: rt::Const<(rt::VTable<CallableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CallableVtable {
        destroy: Callable::destroy,
        delete: |p0| unsafe {
            Callable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Callable::type_name,
        should_be_inlined: |p0, p1| unsafe { Callable::should_be_inlined(p0, OutputType::output_type(p1)) },
        cc_name: Callable::cc_name,
        cc_debug_name: Callable::cc_debug_name,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Macro {
    pub base: Callable,
    pub used: bool,
    pub supports_tsa: bool,
}

impl Macro {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Callable::destroy(this as *mut Callable); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_macro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"macro".as_ptr() }

    #[inline]
    pub unsafe fn should_be_inlined(this: *const Self, output_type: OutputType) -> bool {
        let range = &raw const (*Callable::signature(this as *const Callable)).labels;
        for label in
            rt::each(VectorLabelDeclaration::begin_const(range).__i, VectorLabelDeclaration::end_const(range).__i)
        {
            for type_ in rt::values(
                VectorTypePtrAllocator::begin_const(&raw const (*label).types).__i,
                VectorTypePtrAllocator::end_const(&raw const (*label).types).__i,
            ) {
                if Type::struct_supertype(type_).to_bool() {
                    return true;
                }
            }
        }
        // Intrinsics that are used internally in Torque and implemented as torque
        // code should be inlined and not generate C++ definitions.
        if *<basic_string<i8>>::index(Callable::readable_name(this as *const Callable), 0) as u8 == b'%' {
            return true;
        }
        Callable::should_be_inlined(this as *const Callable, output_type)
    }

    #[inline]
    pub unsafe fn set_used(this: *mut Self) { (*this).used = true; }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { (*this).used }

    #[inline]
    pub unsafe fn set_supports_tsa(this: *mut Self, supports_tsa: bool) { (*this).supports_tsa = supports_tsa; }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        signature: *const Signature,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                kind,
                {
                    <basic_string<i8>>::construct_move(t.p(), external_name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), readable_name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                body,
            );
        }
        let _part = rt::part(this as *mut Callable);
        *(this as *mut *const rt::Table) = &raw const MACRO_VTABLE.0.0.slots as *const rt::Table;
        (*this).used = false;
        (*this).supports_tsa = false;
        if (*signature).parameter_types.var_args {
            {
                report_error::<*const [i8; 38], *const [i8; 38]>(rt::literal(
                    b"Varargs are not supported for macros.\0",
                ));
                return rt::nothing();
            };
        }
    }
}

pub static MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque5MacroE",
    CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroVtable {
    pub destroy: unsafe fn(*mut Macro),
    pub delete: unsafe fn(*mut Macro),
    pub type_name: unsafe fn(*const Macro) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Macro, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const Macro),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const Macro),
}

impl rt::Destroy for Macro {
    #[inline(always)]
    unsafe fn destroy(this: *mut Macro) { Macro::destroy(this) }
}

pub static MACRO_VTABLE: rt::Const<(rt::VTable<MacroVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MACRO_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: MacroVtable {
        destroy: Macro::destroy,
        delete: |p0| unsafe {
            Macro::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Macro::type_name,
        should_be_inlined: |p0, p1| unsafe { Macro::should_be_inlined(p0, OutputType::output_type(p1)) },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

impl DynamicCast for Macro {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { Macro::dynamic_cast(declarable) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacro {
    pub base: Macro,
    pub external_assembler_name: basic_string<i8>,
}

impl ExternMacro {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const EXTERN_MACRO_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).external_assembler_name);
        Macro::destroy(this as *mut Macro);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_extern_macro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn dynamic_cast_2(declarable: *const Declarable) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !Declarable::is_extern_macro(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"ExternMacro".as_ptr() }

    #[inline]
    pub unsafe fn external_assembler_name(this: *const Self) -> *const basic_string<i8> {
        &raw const (*this).external_assembler_name
    }

    #[inline]
    pub unsafe fn cc_name(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move(
                ret,
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"TorqueRuntimeMacroShims::".as_ptr(), Self::external_assembler_name(this));
                            t.live()
                        },
                        c"::".as_ptr(),
                    );
                    t_2.live()
                },
                Callable::external_name(this as *const Callable),
            );
        }
    }

    #[inline]
    pub unsafe fn cc_debug_name(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move(
                ret,
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"TorqueDebugMacroShims::".as_ptr(), Self::external_assembler_name(this));
                            t.live()
                        },
                        c"::".as_ptr(),
                    );
                    t_2.live()
                },
                Callable::external_name(this as *const Callable),
            );
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const basic_string<i8>,
        external_assembler_name: *mut basic_string<i8>,
        signature: *mut Signature,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(Macro::construct(
                this as *mut Macro,
                DeclarableKind::ExternMacro,
                {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), name);
                    t_2.live()
                },
                signature,
                optional::<*mut Statement>::from_nullopt_t_nullopt_t_3(NULLOPT)
            ));
        }

        *(this as *mut *const rt::Table) = &raw const EXTERN_MACRO_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).external_assembler_name, external_assembler_name);
    }
}

pub static EXTERN_MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11ExternMacroE", MACRO_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacroVtable {
    pub destroy: unsafe fn(*mut ExternMacro),
    pub delete: unsafe fn(*mut ExternMacro),
    pub type_name: unsafe fn(*const ExternMacro) -> *const i8,
    pub should_be_inlined: unsafe fn(*const ExternMacro, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const ExternMacro),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const ExternMacro),
}

pub static EXTERN_MACRO_VTABLE: rt::Const<(rt::VTable<ExternMacroVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: EXTERN_MACRO_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ExternMacroVtable {
        destroy: ExternMacro::destroy,
        delete: |p0| unsafe {
            ExternMacro::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: ExternMacro::type_name,
        should_be_inlined: |p0, p1| unsafe {
            Macro::should_be_inlined(p0 as *const Macro, OutputType::output_type(p1))
        },
        cc_name: ExternMacro::cc_name,
        cc_debug_name: ExternMacro::cc_debug_name,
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

impl TorqueMacro {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Macro::destroy(this as *mut Macro); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_torque_macro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn dynamic_cast_2(declarable: *const Declarable) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !Declarable::is_torque_macro(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"TorqueMacro".as_ptr() }

    #[inline]
    pub unsafe fn is_exported_to_csa(this: *const Self) -> bool { (*this).exported_to_csa }

    #[inline]
    pub unsafe fn cc_name(ret: *mut basic_string<i8>, this: *const Self) {
        // Exported functions must have unique and C++-friendly readable names, so
        // prefer those wherever possible.
        Callable::prefix_name_for_cc_output(
            ret,
            if Self::is_exported_to_csa(this) {
                Callable::readable_name(this as *const Callable)
            } else {
                Callable::external_name(this as *const Callable)
            },
        );
    }

    #[inline]
    pub unsafe fn cc_debug_name(ret: *mut basic_string<i8>, this: *const Self) {
        // Exported functions must have unique and C++-friendly readable names, so
        // prefer those wherever possible.
        Callable::prefix_name_for_cc_debug_output(
            ret,
            if Self::is_exported_to_csa(this) {
                Callable::readable_name(this as *const Callable)
            } else {
                Callable::external_name(this as *const Callable)
            },
        );
    }

    #[inline]
    pub unsafe fn construct_with_kind(
        this: *mut Self,
        kind: DeclarableKind,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        signature: *const Signature,
        body: optional<*mut Statement>,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(Macro::construct(
                this as *mut Macro,
                kind,
                {
                    <basic_string<i8>>::construct_move(t.p(), external_name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), readable_name);
                    t_2.live()
                },
                signature,
                body
            ));
        }

        *(this as *mut *const rt::Table) = &raw const TORQUE_MACRO_VTABLE.0.0.slots as *const rt::Table;
        (*this).exported_to_csa = exported_to_csa;
        Declarable::set_is_user_defined(this as *mut Declarable, is_user_defined);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        signature: *const Signature,
        body: optional<*mut Statement>,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(Self::construct_with_kind(
                this,
                DeclarableKind::TorqueMacro,
                {
                    <basic_string<i8>>::construct_move(t.p(), external_name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), readable_name);
                    t_2.live()
                },
                signature,
                body,
                is_user_defined,
                exported_to_csa
            ));
        }
    }
}

pub static TORQUE_MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11TorqueMacroE", MACRO_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroVtable {
    pub destroy: unsafe fn(*mut TorqueMacro),
    pub delete: unsafe fn(*mut TorqueMacro),
    pub type_name: unsafe fn(*const TorqueMacro) -> *const i8,
    pub should_be_inlined: unsafe fn(*const TorqueMacro, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const TorqueMacro),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const TorqueMacro),
}

impl rt::Destroy for TorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMacro) { TorqueMacro::destroy(this) }
}

pub static TORQUE_MACRO_VTABLE: rt::Const<(rt::VTable<TorqueMacroVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TORQUE_MACRO_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TorqueMacroVtable {
        destroy: TorqueMacro::destroy,
        delete: |p0| unsafe {
            TorqueMacro::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: TorqueMacro::type_name,
        should_be_inlined: |p0, p1| unsafe {
            Macro::should_be_inlined(p0 as *const Macro, OutputType::output_type(p1))
        },
        cc_name: TorqueMacro::cc_name,
        cc_debug_name: TorqueMacro::cc_debug_name,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Method {
    pub base: TorqueMacro,
    pub aggregate_type: *mut AggregateType,
}

impl Method {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TorqueMacro::destroy(this as *mut TorqueMacro); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_method(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"Method".as_ptr() }

    #[inline]
    pub unsafe fn should_be_inlined(this: *const Self, output_type: OutputType) -> bool {
        Macro::should_be_inlined(this as *const Macro, output_type)
            || TypeBase::is_struct_type(*VectorTypePtrAllocator::index_const(
                &raw const (*Callable::signature(this as *const Callable)).parameter_types.types,
                (*Callable::signature(this as *const Callable)).implicit_count,
            ) as *const TypeBase)
    }

    #[inline]
    pub unsafe fn aggregate_type(this: *const Self) -> *mut AggregateType { (*this).aggregate_type }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        aggregate_type: *mut AggregateType,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        signature: *const Signature,
        body: *mut Statement,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(TorqueMacro::construct_with_kind(
                this as *mut TorqueMacro,
                DeclarableKind::Method,
                {
                    <basic_string<i8>>::construct_move(t.p(), external_name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), readable_name);
                    t_2.live()
                },
                signature,
                optional::<*mut Statement>::from_v_ref(body),
                true,
                false
            ));
        }
        *(this as *mut *const rt::Table) = &raw const METHOD_VTABLE.0.0.slots as *const rt::Table;
        (*this).aggregate_type = aggregate_type;
    }
}

pub static METHOD_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque6MethodE",
    TORQUE_MACRO_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodVtable {
    pub destroy: unsafe fn(*mut Method),
    pub delete: unsafe fn(*mut Method),
    pub type_name: unsafe fn(*const Method) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Method, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const Method),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const Method),
}

pub static METHOD_VTABLE: rt::Const<(rt::VTable<MethodVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: METHOD_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: MethodVtable {
        destroy: Method::destroy,
        delete: |p0| unsafe {
            Method::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Method::type_name,
        should_be_inlined: |p0, p1| unsafe { Method::should_be_inlined(p0, OutputType::output_type(p1)) },
        cc_name: |p0, p1| unsafe { TorqueMacro::cc_name(p0, p1 as *const TorqueMacro) },
        cc_debug_name: |p0, p1| unsafe { TorqueMacro::cc_debug_name(p0, p1 as *const TorqueMacro) },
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

impl Builtin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BUILTIN_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).use_counter_name);
        Callable::destroy(this as *mut Callable);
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
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_builtin(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"builtin".as_ptr() }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> BuiltinKind { (*this).kind }

    #[inline]
    pub unsafe fn use_counter_name(ret: *mut OptionalStringBasicString, this: *const Self) {
        OptionalStringBasicString::construct_copy(ret, &raw const (*this).use_counter_name);
    }

    #[inline]
    pub unsafe fn is_stub(this: *const Self) -> bool { matches!((*this).kind, BuiltinKind::Stub) }

    #[inline]
    pub unsafe fn is_var_args_java_script(this: *const Self) -> bool {
        matches!((*this).kind, BuiltinKind::VarArgsJavaScript)
    }

    #[inline]
    pub unsafe fn is_fixed_args_java_script(this: *const Self) -> bool {
        matches!((*this).kind, BuiltinKind::FixedArgsJavaScript)
    }

    #[inline]
    pub unsafe fn is_java_script(this: *const Self) -> bool {
        Self::is_var_args_java_script(this) || Self::is_fixed_args_java_script(this)
    }

    #[inline]
    pub unsafe fn has_custom_interface_descriptor(this: *const Self) -> bool {
        bitand_4::<BuiltinFlag, i32>((*this).flags, BuiltinFlag::CustomInterfaceDescriptor).to_i32() != 0
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        kind: BuiltinKind,
        flags: Flags<BuiltinFlag, i32>,
        signature: *const Signature,
        use_counter_name: *mut OptionalStringBasicString,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                DeclarableKind::Builtin,
                {
                    <basic_string<i8>>::construct_move(t.p(), external_name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), readable_name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                body,
            );
        }

        *(this as *mut *const rt::Table) = &raw const BUILTIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = kind;
        (*this).flags = flags;
        OptionalStringBasicString::construct_copy(&raw mut (*this).use_counter_name, use_counter_name);
    }
}

pub static BUILTIN_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7BuiltinE",
    CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinVtable {
    pub destroy: unsafe fn(*mut Builtin),
    pub delete: unsafe fn(*mut Builtin),
    pub type_name: unsafe fn(*const Builtin) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Builtin, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const Builtin),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const Builtin),
}

pub static BUILTIN_VTABLE: rt::Const<(rt::VTable<BuiltinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BUILTIN_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: BuiltinVtable {
        destroy: Builtin::destroy,
        delete: |p0| unsafe {
            Builtin::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Builtin::type_name,
        should_be_inlined: |p0, p1| unsafe {
            Callable::should_be_inlined(p0 as *const Callable, OutputType::output_type(p1))
        },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

impl DynamicCast for Builtin {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { Builtin::dynamic_cast(declarable) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunction {
    pub base: Callable,
}

impl RuntimeFunction {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Callable::destroy(this as *mut Callable); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_runtime_function(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"runtime".as_ptr() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const basic_string<i8>, signature: *const Signature) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                DeclarableKind::RuntimeFunction,
                {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                optional::<*mut Statement>::from_nullopt_t_nullopt_t_3(NULLOPT),
            );
        }
        *(this as *mut *const rt::Table) = &raw const RUNTIME_FUNCTION_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static RUNTIME_FUNCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15RuntimeFunctionE", CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunctionVtable {
    pub destroy: unsafe fn(*mut RuntimeFunction),
    pub delete: unsafe fn(*mut RuntimeFunction),
    pub type_name: unsafe fn(*const RuntimeFunction) -> *const i8,
    pub should_be_inlined: unsafe fn(*const RuntimeFunction, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const RuntimeFunction),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const RuntimeFunction),
}

pub static RUNTIME_FUNCTION_VTABLE: rt::Const<(rt::VTable<RuntimeFunctionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RUNTIME_FUNCTION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RuntimeFunctionVtable {
        destroy: RuntimeFunction::destroy,
        delete: |p0| unsafe {
            RuntimeFunction::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: RuntimeFunction::type_name,
        should_be_inlined: |p0, p1| unsafe {
            Callable::should_be_inlined(p0 as *const Callable, OutputType::output_type(p1))
        },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

impl DynamicCast for RuntimeFunction {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { RuntimeFunction::dynamic_cast(declarable) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intrinsic {
    pub base: Callable,
}

impl Intrinsic {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Callable::destroy(this as *mut Callable); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_intrinsic(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"intrinsic".as_ptr() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>, signature: *const Signature) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                DeclarableKind::Intrinsic,
                {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                optional::<*mut Statement>::from_nullopt_t_nullopt_t_3(NULLOPT),
            );
        }
        let _part = rt::part(this as *mut Callable);
        *(this as *mut *const rt::Table) = &raw const INTRINSIC_VTABLE.0.0.slots as *const rt::Table;
        if (*signature).parameter_types.var_args {
            {
                report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                    b"Varargs are not supported for intrinsics.\0",
                ));
                return rt::nothing();
            };
        }
    }
}

pub static INTRINSIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9IntrinsicE",
    CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicVtable {
    pub destroy: unsafe fn(*mut Intrinsic),
    pub delete: unsafe fn(*mut Intrinsic),
    pub type_name: unsafe fn(*const Intrinsic) -> *const i8,
    pub should_be_inlined: unsafe fn(*const Intrinsic, i32) -> bool,
    pub cc_name: unsafe fn(*mut basic_string<i8>, *const Intrinsic),
    pub cc_debug_name: unsafe fn(*mut basic_string<i8>, *const Intrinsic),
}

pub static INTRINSIC_VTABLE: rt::Const<(rt::VTable<IntrinsicVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: INTRINSIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: IntrinsicVtable {
        destroy: Intrinsic::destroy,
        delete: |p0| unsafe {
            Intrinsic::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Intrinsic::type_name,
        should_be_inlined: |p0, p1| unsafe {
            Callable::should_be_inlined(p0 as *const Callable, OutputType::output_type(p1))
        },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeConstraint {
    pub upper_bound: optional<*const Type>,
}

impl TypeConstraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { upper_bound: optional::<*const Type>::new_3() } }

    #[inline]
    pub unsafe fn unconstrained() -> Self { Self::new() }

    #[inline]
    pub unsafe fn subtype_constraint(upper_bound: *const Type) -> Self {
        let mut result: Self = Self::new();
        result.upper_bound = optional::<*const Type>::from_v_ref(upper_bound);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarableVtable<SpecializationType, DeclarationType> {
    pub base: Declarable,
    pub name: basic_string<i8>,
    pub generic_declaration: DeclarationType,
    pub specializations: unordered_map<
        VectorTypePtrAllocator,
        SpecializationType,
        hash<VectorTypePtrAllocator>,
        equal_to<VectorTypePtrAllocator>,
    >,
    pub constraints: optional_2<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>,
    pub _of: std::marker::PhantomData<SpecializationType>,
}

impl GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const GENERIC_DECLARABLE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::destroy_7(&raw mut (*this).constraints);
        UnorderedMapType::destroy_9(&raw mut (*this).specializations);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        Declarable::destroy(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn declaration(this: *const Self) -> *mut TypeDeclaration { (*(*this).generic_declaration).declaration }

    #[inline]
    pub unsafe fn generic_parameters(this: *const Self) -> *const VectorGenericParameter {
        &raw const (*(*this).generic_declaration).generic_parameters
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        name: *const basic_string<i8>,
        generic_declaration: *mut GenericTypeDeclaration,
    ) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = &raw const GENERIC_DECLARABLE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);

        (*this).generic_declaration = generic_declaration;
        (*this).specializations = UnorderedMapType::new();

        (*this).constraints = optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::new();
    }
}

impl GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const GENERIC_DECLARABLE_CALLABLE_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::destroy_7(&raw mut (*this).constraints);
        UnorderedMapCallable::destroy_9(&raw mut (*this).specializations);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        Declarable::destroy(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name }

    #[inline]
    pub unsafe fn declaration(this: *const Self) -> *mut CallableDeclaration {
        (*(*this).generic_declaration).declaration
    }

    #[inline]
    pub unsafe fn generic_parameters(this: *const Self) -> *const VectorGenericParameter {
        &raw const (*(*this).generic_declaration).generic_parameters
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        name: *const basic_string<i8>,
        generic_declaration: *mut GenericCallableDeclaration,
    ) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = &raw const GENERIC_DECLARABLE_CALLABLE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);

        (*this).generic_declaration = generic_declaration;
        (*this).specializations = UnorderedMapCallable::new();

        (*this).constraints = optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::new();
    }
}

impl<SpecializationType: Copy, T: Copy> GenericDeclarableVtable<SpecializationType, *mut T> {
    #[inline]
    pub unsafe fn add_specialization(
        this: *mut Self,
        type_arguments: *const VectorTypePtrAllocator,
        specialization: SpecializationType,
    ) where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<VectorTypePtrAllocator, SpecializationType>,
                pair<VectorTypePtrAllocator, SpecializationType>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<VectorTypePtrAllocator, SpecializationType>,
                        pair<VectorTypePtrAllocator, SpecializationType>,
                    >,
                >,
            >,
        >: rt::Destroy,
        Self: GenericParameters,
        __hash_node<
            __hash_value_type<VectorTypePtrAllocator, SpecializationType>,
            pair<VectorTypePtrAllocator, SpecializationType>,
        >: Construct<
                *const VectorTypePtrAllocator,
                allocator<
                    __hash_node<
                        __hash_value_type<VectorTypePtrAllocator, SpecializationType>,
                        pair<VectorTypePtrAllocator, SpecializationType>,
                    >,
                >,
                tuple<*const VectorTypePtrAllocator>,
            >,
    {
        {
            rt::local!(violation, OptionalStringBasicString);
            rt::ok!(find_constraint_violation(violation, type_arguments, rt::ok!(Self::constraints(this))));
            let _violation = rt::guard(violation);
            if OptionalStringBasicString::to_bool(violation) {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        MessageBuilder::throw({
                            error::<*mut basic_string<i8>, *mut basic_string<i8>>(
                                t.p(),
                                OptionalStringBasicString::deref_mut(violation),
                            );
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        *unordered_map::<
            VectorTypePtrAllocator,
            SpecializationType,
            hash<VectorTypePtrAllocator>,
            equal_to<VectorTypePtrAllocator>,
        >::index(&raw mut (*this).specializations, type_arguments) = specialization;
    }

    #[inline]
    pub unsafe fn get_specialization(
        this: *const Self,
        type_arguments: *const VectorTypePtrAllocator,
    ) -> optional<SpecializationType>
    where
        optional<SpecializationType>: New_6,
    {
        let it: __hash_map_const_iterator<
            __hash_const_iterator<
                *mut __hash_node<
                    __hash_value_type<VectorTypePtrAllocator, SpecializationType>,
                    pair<VectorTypePtrAllocator, SpecializationType>,
                >,
            >,
        > = unordered_map::<
            VectorTypePtrAllocator,
            SpecializationType,
            hash<VectorTypePtrAllocator>,
            equal_to<VectorTypePtrAllocator>,
        >::find_const(&raw const (*this).specializations, type_arguments);
        if !eq_hash_const_iterator::<VectorTypePtrAllocator, SpecializationType>(
            it,
            unordered_map::<
                VectorTypePtrAllocator,
                SpecializationType,
                hash<VectorTypePtrAllocator>,
                equal_to<VectorTypePtrAllocator>,
            >::end_const(&raw const (*this).specializations),
        ) {
            return optional::from_v_2((*it.arrow()).second);
        }
        <optional<SpecializationType> as New_6>::new(NULLOPT)
    }

    #[inline]
    pub unsafe fn constraints(this: *mut Self) -> *const VectorTypeConstraint
    where
        Self: GenericParameters,
    {
        if !optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::to_bool(&raw const (*this).constraints)
        {
            {
                rt::temp!(t, VectorTypeConstraint);
                optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::assign_v_move(
                    &raw mut (*this).constraints,
                    {
                        rt::ok!(compute_constraints(
                            t.p(),
                            Declarable::parent_scope(this as *const Declarable),
                            <Self as GenericParameters>::generic_parameters(this)
                        ));
                        t.live()
                    },
                );
            }
        }
        optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::deref_mut(&raw mut (*this).constraints)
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarableVtable_2<SpecializationType, DeclarationType> {
    pub destroy: unsafe fn(*mut GenericDeclarableVtable<SpecializationType, DeclarationType>),
    pub delete: unsafe fn(*mut GenericDeclarableVtable<SpecializationType, DeclarationType>),
    pub type_name: unsafe fn(*const GenericDeclarableVtable<SpecializationType, DeclarationType>) -> *const i8,
    pub _of: std::marker::PhantomData<SpecializationType>,
}

impl rt::Destroy for GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>) {
        GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::destroy(this)
    }
}

pub static GENERIC_DECLARABLE_TYPE_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarableVtable_2<*const Type, *mut GenericTypeDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_DECLARABLE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericDeclarableVtable_2::<*const Type, *mut GenericTypeDeclaration> {
        destroy: GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::destroy,
        delete: |p0| unsafe {
            GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: |p0| unsafe { Declarable::type_name(p0 as *const Declarable) },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>) {
        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::destroy(this)
    }
}

pub static GENERIC_DECLARABLE_CALLABLE_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarableVtable_2<*mut Callable, *mut GenericCallableDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GENERIC_DECLARABLE_2_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericDeclarableVtable_2::<*mut Callable, *mut GenericCallableDeclaration> {
        destroy: GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::destroy,
        delete: |p0| unsafe {
            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: |p0| unsafe { Declarable::type_name(p0 as *const Declarable) },
        _of: std::marker::PhantomData,
    },
},));

pub trait GenericParameters: Sized {
    unsafe fn generic_parameters(this: *const Self) -> *const VectorGenericParameter;
}

impl GenericParameters for GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration> {
    #[inline(always)]
    unsafe fn generic_parameters(this: *const Self) -> *const VectorGenericParameter {
        GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::generic_parameters(this)
    }
}

impl GenericParameters for GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration> {
    #[inline(always)]
    unsafe fn generic_parameters(this: *const Self) -> *const VectorGenericParameter {
        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallable {
    pub base: GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
}

impl GenericCallable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::destroy(
            this as *mut GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
        );
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_generic_callable(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"generic_callable".as_ptr() }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const basic_string<i8>,
        generic_declaration: *mut GenericCallableDeclaration,
    ) {
        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::construct(
            this as *mut GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            DeclarableKind::GenericCallable,
            name,
            generic_declaration,
        );
        (*this).base.base.vptr = &raw const GENERIC_CALLABLE_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GENERIC_CALLABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15GenericCallableE",
        GENERIC_DECLARABLE_2_TYPE_INFO.p() as *const rt::TypeInfo,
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
    type_info: GENERIC_CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericCallableVtable {
        destroy: GenericCallable::destroy,
        delete: |p0| unsafe {
            GenericCallable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: GenericCallable::type_name,
    },
},));

impl DynamicCast for GenericCallable {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { GenericCallable::dynamic_cast(declarable) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericType {
    pub base: GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
}

impl GenericType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::destroy(
            this as *mut GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
        );
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_generic_type(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"generic_type".as_ptr() }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const basic_string<i8>,
        generic_declaration: *mut GenericTypeDeclaration,
    ) {
        GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::construct(
            this as *mut GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
            DeclarableKind::GenericType,
            name,
            generic_declaration,
        );
        (*this).base.base.vptr = &raw const GENERIC_TYPE_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GENERIC_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque11GenericTypeE",
        GENERIC_DECLARABLE_TYPE_INFO.p() as *const rt::TypeInfo,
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
    type_info: GENERIC_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericTypeVtable {
        destroy: GenericType::destroy,
        delete: |p0| unsafe {
            GenericType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: GenericType::type_name,
    },
},));

impl DynamicCast for GenericType {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { GenericType::dynamic_cast(declarable) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAlias {
    pub vptr: *const rt::Table,
    pub kind: DeclarableKind,
    pub parent_scope: *mut Scope,
    pub position: SourcePosition,
    pub identifier_position: SourcePosition,
    pub is_user_defined: bool,
    pub being_resolved: bool,
    pub delayed: optional<*mut TypeDeclaration>,
    pub type_: optional<*const Type>,
    pub redeclaration: bool,
    pub declaration_position: SourcePosition,
}

impl TypeAlias {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Declarable::destroy(this as *mut Declarable); }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_type_alias(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"type_alias".as_ptr() }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type {
        if (*(this as *mut Self)).type_.to_bool() {
            return *optional::<*const Type>::deref_mut(&raw mut (*(this as *mut Self)).type_);
        }
        rt::ok!(Self::resolve(this))
    }

    #[inline]
    pub unsafe fn is_redeclaration(this: *const Self) -> bool { (*this).redeclaration }

    #[inline]
    pub unsafe fn get_declaration_position(this: *const Self) -> SourcePosition { (*this).declaration_position }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_: *const Type,
        redeclaration: bool,
        declaration_position: SourcePosition,
    ) {
        *(this as *mut Declarable) = Declarable::new(DeclarableKind::TypeAlias);

        (*this).vptr = &raw const TYPE_ALIAS_VTABLE.0.0.slots as *const rt::Table;
        (*this).being_resolved = false;
        (*this).delayed = optional::<*mut TypeDeclaration>::new_4();
        (*this).type_ = optional::<*const Type>::from_v_ref(type_);
        (*this).redeclaration = redeclaration;
        (*this).declaration_position = declaration_position;
    }

    #[inline]
    pub unsafe fn construct_type_declaration(
        this: *mut Self,
        type_: *mut TypeDeclaration,
        redeclaration: bool,
        declaration_position: SourcePosition,
    ) {
        *(this as *mut Declarable) = Declarable::new(DeclarableKind::TypeAlias);

        (*this).vptr = &raw const TYPE_ALIAS_VTABLE.0.0.slots as *const rt::Table;
        (*this).being_resolved = false;
        (*this).delayed = optional::<*mut TypeDeclaration>::from_v_ref(type_);
        (*this).type_ = optional::<*const Type>::new_3();
        (*this).redeclaration = redeclaration;
        (*this).declaration_position = declaration_position;
    }
}

pub static TYPE_ALIAS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9TypeAliasE", DECLARABLE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasVtable {
    pub destroy: unsafe fn(*mut TypeAlias),
    pub delete: unsafe fn(*mut TypeAlias),
    pub type_name: unsafe fn(*const TypeAlias) -> *const i8,
}

pub static TYPE_ALIAS_VTABLE: rt::Const<(rt::VTable<TypeAliasVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_ALIAS_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeAliasVtable {
        destroy: TypeAlias::destroy,
        delete: |p0| unsafe {
            TypeAlias::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: TypeAlias::type_name,
    },
},));

impl DynamicCast for TypeAlias {
    #[inline(always)]
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self { TypeAlias::dynamic_cast(declarable) }
}

impl QualifiedName {
    pub unsafe fn parse(ret: *mut Self, mut qualified_name: basic_string_view<i8, CharTraitsI8>) {
        rt::scoped!(VectorStringAllocator, qualifications = VectorStringAllocator::new());
        loop {
            let namespace_delimiter_index: usize = qualified_name.find_str(c"::".as_ptr(), 0);
            if namespace_delimiter_index == usize::MAX {
                break;
            }
            VectorStringAllocator::emplace_back_string_view_basic_string_view(
                &raw mut qualifications,
                &mut qualified_name.substr(0, namespace_delimiter_index),
            );
            qualified_name = qualified_name.substr(namespace_delimiter_index.wrapping_add(2), usize::MAX);
        }
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            Self::construct_with_namespace_qualification(
                ret,
                {
                    *t.p() = VectorStringAllocator::new_move(&raw mut qualifications);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_t(t_2.p(), qualified_name, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
}

pub unsafe fn print_qualified_name(os: *mut basic_ostream, name: *const QualifiedName) -> *mut basic_ostream {
    for qualifier in rt::each(
        VectorStringAllocator::begin_const(&raw const (*name).namespace_qualification).__i,
        VectorStringAllocator::end_const(&raw const (*name).namespace_qualification).__i,
    ) {
        print_str(print_string(os, qualifier), c"::".as_ptr());
    }
    print_string(os, &raw const (*name).name)
}

pub trait PrintType<T>: Sized {
    unsafe fn print_type(os: *mut basic_ostream, t: *const T) -> *mut basic_ostream;
}

pub unsafe fn print_callable(os: *mut basic_ostream, m: *const Callable) -> *mut basic_ostream {
    print_str(print_string(print_str(os, c"callable ".as_ptr()), Callable::readable_name(m)), c"(".as_ptr());
    if (*Callable::signature(m)).implicit_count != 0 {
        print_str(os, c"implicit ".as_ptr());
        rt::local!(implicit_parameter_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_with_first_first_type(
            implicit_parameter_types,
            VectorTypePtrAllocator::begin_const(&raw const (*Callable::signature(m)).parameter_types.types),
            VectorTypePtrAllocator::begin_const(&raw const (*Callable::signature(m)).parameter_types.types)
                .add((*Callable::signature(m)).implicit_count as isize),
        );
        let _implicit_parameter_types = rt::guard(implicit_parameter_types);
        print_str(rt::ok!(print_type_ptr(os, implicit_parameter_types)), c")(".as_ptr());
        rt::local!(explicit_parameter_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_with_first_first_type(
            explicit_parameter_types,
            VectorTypePtrAllocator::begin_const(&raw const (*Callable::signature(m)).parameter_types.types)
                .add((*Callable::signature(m)).implicit_count as isize),
            VectorTypePtrAllocator::end_const(&raw const (*Callable::signature(m)).parameter_types.types),
        );
        let _explicit_parameter_types = rt::guard(explicit_parameter_types);
        rt::ok!(print_type_ptr(os, explicit_parameter_types));
    } else {
        rt::ok!(print_parameter_types(os, &raw const (*Callable::signature(m)).parameter_types));
    }
    rt::ok!(print_type(print_str(os, c"): ".as_ptr()), (*Callable::signature(m)).return_type));
    os
}

impl PrintType<Callable> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_type(os: Self, m: *const Callable) -> Self { print_callable(os, m) }
}

pub unsafe fn print_builtin(os: *mut basic_ostream, b: *const Builtin) -> *mut basic_ostream {
    print_parameter_types(
        print_string(
            print_str(
                print_type(
                    print_str(os, c"builtin ".as_ptr()),
                    (*Callable::signature(b as *const Callable)).return_type,
                ),
                c" ".as_ptr(),
            ),
            Callable::readable_name(b as *const Callable),
        ),
        &raw const (*Callable::signature(b as *const Callable)).parameter_types,
    );
    os
}

pub unsafe fn print_runtime_function(os: *mut basic_ostream, b: *const RuntimeFunction) -> *mut basic_ostream {
    print_parameter_types(
        print_string(
            print_str(
                print_type(
                    print_str(os, c"runtime function ".as_ptr()),
                    (*Callable::signature(b as *const Callable)).return_type,
                ),
                c" ".as_ptr(),
            ),
            Callable::readable_name(b as *const Callable),
        ),
        &raw const (*Callable::signature(b as *const Callable)).parameter_types,
    );
    os
}

pub unsafe fn print_generic_callable(os: *mut basic_ostream, g: *const GenericCallable) -> *mut basic_ostream {
    print_str(
        print_string(
            print_str(os, c"generic ".as_ptr()),
            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                g as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            ),
        ),
        c"<".as_ptr(),
    );
    print_comma_separated_list_list::<GenericParameter, PrintGenericCallableClosure>(
        os,
        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters(
            g as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
        ),
        &mut PrintGenericCallableClosure { _empty: 0 },
    );
    print_str(os, c">".as_ptr());
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintGenericCallableClosure {
    pub _empty: u8,
}

impl PrintGenericCallableClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, identifier: *const GenericParameter) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*(*identifier).name).value);
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, identifier: *const T);
}

impl Call<GenericParameter> for PrintGenericCallableClosure {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, identifier: *const GenericParameter) {
        PrintGenericCallableClosure::call(ret, this, identifier)
    }
}

impl SpecializationRequester {
    pub unsafe fn construct(this: *mut Self, position: SourcePosition, mut s: *mut Scope, name: *mut basic_string<i8>) {
        (*this).position = position;
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        // Skip scopes that are not related to template specializations, they might be
        // stack-allocated and not live for long enough.
        while !s.is_null() && Self::is_none(Scope::get_specialization_requester(s)) {
            s = Declarable::parent_scope(s as *const Declarable);
        }
        (*this).scope = s;
    }
}

impl Scope {
    pub unsafe fn lookup(ret: *mut VectorDeclarablePtrAllocator, this: *mut Self, name: *const QualifiedName) {
        if !VectorStringAllocator::empty(&raw const (*name).namespace_qualification)
            && <basic_string<i8>>::empty(VectorStringAllocator::index_const(
                &raw const (*name).namespace_qualification,
                0,
            ))
        {
            {
                rt::temp!(t, QualifiedName);
                rt::ok!(Self::lookup(ret, GlobalContext::get_default_namespace() as *mut Self, {
                    QualifiedName::drop_first_namespace_qualification(t.p(), name);
                    t.live()
                }));
            }
            return;
        }
        *ret = VectorDeclarablePtrAllocator::new();
        let _result = rt::guard(ret);
        if !Declarable::parent_scope(this as *const Declarable).is_null() {
            {
                rt::temp!(t, VectorDeclarablePtrAllocator);
                VectorDeclarablePtrAllocator::assign_move_vector_move(ret, {
                    rt::ok!(Self::lookup(t.p(), Declarable::parent_scope(this as *const Declarable), name));
                    t.live()
                });
            }
        }
        {
            let mut range = rt::room!(VectorDeclarablePtrAllocator);
            rt::ok!(Self::lookup_shallow(&raw mut range, this, name));
            let _range = rt::guard(&raw mut range);
            for declarable in rt::values(
                VectorDeclarablePtrAllocator::begin(&raw mut range).__i,
                VectorDeclarablePtrAllocator::end(&raw mut range).__i,
            ) {
                VectorDeclarablePtrAllocator::push_back_4(ret, declarable);
            }
        }
        core::mem::forget(_result);
    }
}

impl TypeConstraint {
    pub unsafe fn is_violated(ret: *mut OptionalStringBasicString, this: *const Self, type_: *const Type) {
        if (*this).upper_bound.to_bool()
            && !((**(type_ as *const *const TypeVtable)).is_subtype_of)(
                type_,
                *optional::<*const Type>::deref(&raw const (*this).upper_bound),
            )
        {
            if TypeBase::is_top_type(type_ as *const TypeBase) {
                {
                    rt::temp!(t, basic_string<i8>);
                    OptionalStringBasicString::construct_from_v_string(ret, {
                        TopType::reason(t.p(), TopType::cast(type_ as *const TypeBase));
                        t.live()
                    });
                }
                return;
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    OptionalStringBasicString::construct_from_v(ret, {
                        rt::ok!(to_string_type_type_type::<10, 21>(
                            t.p(),
                            rt::literal(b"expected \0"),
                            type_,
                            rt::literal(b" to be a subtype of \0"),
                            *optional::<*const Type>::deref(&raw const (*this).upper_bound)
                        ));
                        t.live()
                    });
                }
                return;
            }
        }
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
    }
}

pub unsafe fn find_constraint_violation(
    ret: *mut OptionalStringBasicString,
    types: *const VectorTypePtrAllocator,
    constraints: *const VectorTypeConstraint,
) {
    let mut i: usize = 0;
    while i < VectorTypePtrAllocator::size(types) {
        {
            rt::local!(violation, OptionalStringBasicString);
            rt::ok!(TypeConstraint::is_violated(
                violation,
                VectorTypeConstraint::index_const(constraints, i),
                *VectorTypePtrAllocator::index_const(types, i)
            ));
            let _violation = rt::guard(violation);
            if OptionalStringBasicString::to_bool(violation) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    OptionalStringBasicString::construct_from_v(ret, {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(
                                    t.p(),
                                    c"Could not instantiate generic, ".as_ptr(),
                                    OptionalStringBasicString::deref_mut(violation),
                                );
                                t.live()
                            },
                            c".".as_ptr(),
                        );
                        t_2.live()
                    });
                }
                return;
            }
        }
        i += 1;
    }
    *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

pub unsafe fn compute_constraints(
    ret: *mut VectorTypeConstraint,
    scope: *mut Scope,
    parameters: *const VectorGenericParameter,
) {
    rt::local!(scope_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
    ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(scope_scope, scope);
    let _scope_scope = rt::guard(scope_scope);
    *ret = VectorTypeConstraint::new();
    let _result = rt::guard(ret);
    for parameter in
        rt::each(VectorGenericParameter::begin_const(parameters).__i, VectorGenericParameter::end_const(parameters).__i)
    {
        if (*parameter).constraint.to_bool() {
            VectorTypeConstraint::push_back_move_move_5(
                ret,
                TypeConstraint::subtype_constraint(rt::ok!(TypeVisitor::compute_type(
                    *optional::<*mut TypeExpression>::deref(&raw const (*parameter).constraint)
                ))),
            );
        } else {
            VectorTypeConstraint::push_back_move_move_5(ret, TypeConstraint::unconstrained());
        }
    }
    core::mem::forget(_result);
}

impl GenericCallable {
    pub unsafe fn infer_specialization_types(
        ret: *mut TypeArgumentInference,
        this: *mut Self,
        explicit_specialization_types: *const VectorTypePtrAllocator,
        arguments: *const VectorTypePtrOptionalAllocator,
    ) {
        let parameters =
            &raw const (*GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
                this as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            ))
            .parameters
            .types;
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
            generic_scope,
            Declarable::parent_scope(this as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        rt::ok!(TypeArgumentInference::construct(
            ret,
            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters(
                this as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>
            ),
            explicit_specialization_types,
            parameters,
            arguments
        ));
        let _inference = rt::guard(ret);
        if !TypeArgumentInference::has_failed(ret) {
            {
                rt::local!(violation, OptionalStringBasicString);
                {
                    rt::temp!(t, VectorTypePtrAllocator);
                    rt::ok!(find_constraint_violation(
                        violation,
                        {
                            TypeArgumentInference::get_result(t.p(), ret);
                            t.live()
                        },
                        rt::ok!(
                            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::constraints(
                                this as *mut GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>
                            )
                        )
                    ));
                }
                let _violation = rt::guard(violation);
                if OptionalStringBasicString::to_bool(violation) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        TypeArgumentInference::fail(ret, {
                            <basic_string<i8>>::construct_copy(t.p(), OptionalStringBasicString::deref_mut(violation));
                            t.live()
                        });
                    }
                }
            }
        }
        core::mem::forget(_inference);
    }

    pub unsafe fn callable_body(this: *mut Self) -> optional<*mut Statement> {
        let macro_decl: *mut TorqueMacroDeclaration = TorqueMacroDeclaration::dynamic_cast(GenericDeclarableVtable::<
            *mut Callable,
            *mut GenericCallableDeclaration,
        >::declaration(
            this as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
        ) as *mut AstNode);
        if !macro_decl.is_null() {
            (*macro_decl).body
        } else {
            let builtin_decl: *mut TorqueBuiltinDeclaration =
                TorqueBuiltinDeclaration::dynamic_cast(GenericDeclarableVtable::<
                    *mut Callable,
                    *mut GenericCallableDeclaration,
                >::declaration(
                    this as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
                ) as *mut AstNode);
            if !builtin_decl.is_null() {
                (*builtin_decl).body
            } else {
                optional::<*mut Statement>::from_nullopt_t_nullopt_t_3(NULLOPT)
            }
        }
    }
}

impl Namespace {
    pub unsafe fn is_default_namespace(this: *const Self) -> bool {
        this == GlobalContext::get_default_namespace() as *const Self
    }

    pub unsafe fn is_test_namespace(this: *const Self) -> bool { eq_str(Self::name(this), *TEST_NAMESPACE_NAME.p()) }
}

impl TypeAlias {
    pub unsafe fn resolve(this: *const Self) -> *const Type {
        if !(*(this as *mut Self)).type_.to_bool() {
            rt::local!(scope_activator, ContextualVariableScope<CurrentScope, *mut Scope>);
            ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
                scope_activator,
                Declarable::parent_scope(this as *const Declarable),
            );
            let _scope_activator = rt::guard(scope_activator);
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                position_activator,
                &mut Declarable::position(this as *const Declarable),
            );
            let _position_activator = rt::guard(position_activator);
            let decl = *optional::<*mut TypeDeclaration>::deref_mut(&raw mut (*(this as *mut Self)).delayed);
            if (*(this as *mut Self)).being_resolved {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                print_str(
                    print_string(
                        print_str(
                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"Cannot create type ".as_ptr(),
                        ),
                        &raw const (*(*decl).name).value,
                    ),
                    c" due to circular dependencies.".as_ptr(),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            (*(this as *mut Self)).type_ =
                optional::<*const Type>::from_v(rt::ok!(TypeVisitor::compute_type_type_declaration(
                    decl,
                    &mut rt::scoped(OptionalGenericType::from_nullopt_t(NULLOPT)).0,
                    std::ptr::null_mut::<Scope>()
                )));
        }
        *optional::<*const Type>::deref_mut(&raw mut (*(this as *mut Self)).type_)
    }
}
