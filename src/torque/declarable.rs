// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarable.cc, src/torque/declarable.h

use crate::lib::memory::allocator;
use crate::lib::optional::nullopt_t;
use crate::lib::string::string;
use crate::lib::vector::vector;
#[cfg(feature = "torque_base")]
use crate::lib::optional::{MaybeSpecializationKey, OptionalTypeConstraint, OptionalVisitResult};
#[cfg(feature = "torque_base")]
use crate::lib::unordered_map::UnorderedMapDeclarable;
#[cfg(feature = "torque_base")]
use crate::lib::vector::{LabelDeclarationVector, NameVector, TypeVector, VectorTypePtr};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    AstNode, Expression, GenericCallableDeclaration, GenericParameter, GenericTypeDeclaration, Identifier, Statement,
    TorqueBuiltinDeclaration, TorqueMacroDeclaration, TypeDeclaration, TypeExpression,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::declarable::{GENERIC_DECLARABLE_2_TYPE_INFO, GENERIC_DECLARABLE_TYPE_INFO};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarations::DynamicCast;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::GlobalContext;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::type_inference::TypeArgumentInference;
#[cfg(feature = "torque_base")]
use crate::src::torque::type_visitor::TypeVisitor;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, Signature, TopType, Type, TypeBase, VisitResult, print_parameter_types, print_type,
    print_type_vector,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{
    Call, MessageBuilder, PrintType, TEST_NAMESPACE_NAME, error, print_comma_separated_list_with_transform,
    report_error, report_error_i8_4, to_string_type_type_type,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::equal_to;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, __hash_node_destructor};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructWithHashExpression, Delete, unique_ptr_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::{ostream, print_str, print_string};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::sstream::stringstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{add_copy, add_str_copy, add_str_string, eq_str};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tuple_1;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::{__hash_map_const_iterator, eq_hash_const_iterator, unordered_map};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::__hash_value_type;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::{Flags, bitand_4};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::hashing::hash;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::ConstructMove;
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;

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
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).name);
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).namespace_qualification);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn with_namespace_qualification(
        namespace_qualification: *mut vector<string, allocator<string>>,
        name: *mut string,
    ) -> Self {
        Self {
            namespace_qualification: vector::<string, allocator<string>>::new_move(namespace_qualification),
            name: string::new_move(name),
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new(name: *mut string) -> Self {
        Self::with_namespace_qualification(
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            &mut rt::scoped(string::new_move(name)).0,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn has_namespace_qualification(this: *const Self) -> bool {
        !vector::<string, allocator<string>>::empty(&raw const (*this).namespace_qualification)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn drop_first_namespace_qualification(ret: *mut Self, this: *const Self) {
        *ret = {
            Self::with_namespace_qualification(
                &mut rt::scoped(vector::<string, allocator<string>>::with_first_first_string_ptr(
                    vector::<string, allocator<string>>::begin(&raw const (*this).namespace_qualification).add(1),
                    vector::<string, allocator<string>>::end(&raw const (*this).namespace_qualification),
                ))
                .0,
                &mut rt::scoped(string::new_copy(&raw const (*this).name)).0,
            )
        };
    }
}

impl rt::Destroy for QualifiedName {
    #[inline(always)]
    unsafe fn destroy(this: *mut QualifiedName) { QualifiedName::destroy(this) }
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
impl Declarable {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DeclarableVtable)).delete)(this) }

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

    #[inline(always)]
    pub unsafe fn dyn_type_name(this: *const Self) -> *const i8 {
        ((**(this as *const *const DeclarableVtable)).type_name)(this)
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
            vptr: rt::table!(DECLARABLE_VTABLE),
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

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarableVtable {
    pub destroy: unsafe fn(*mut Declarable),
    pub delete: unsafe fn(*mut Declarable),
    pub type_name: unsafe fn(*const Declarable) -> *const i8,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for Declarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Declarable) { Declarable::destroy(this) }
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
rt::forward!(Declarable as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Information about what code caused a specialization to exist. This is used
/// for error reporting.
#[cfg(feature = "torque_base")]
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
    pub name: string,
}

#[cfg(feature = "torque_base")]
impl SpecializationRequester {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { position: (*other).position, scope: (*other).scope, name: string::new_copy(&raw const (*other).name) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).position = (*other).position;
        (*this).scope = (*other).scope;
        string::assign_str_str_2(&raw mut (*this).name, &raw const (*other).name);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn none(ret: *mut Self) {
        Self::construct(
            ret,
            SourcePosition::invalid(),
            std::ptr::null_mut::<Scope>(),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[inline]
    pub unsafe fn is_none(this: *const Self) -> bool {
        SourcePosition::eq(&raw const (*this).position, &SourcePosition::invalid())
            && (*this).scope.is_null()
            && eq_str(&raw const (*this).name, rt::EMPTY.as_ptr())
    }
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for SpecializationRequester {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationRequester) { SpecializationRequester::destroy(this) }
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
impl Scope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SCOPE_VTABLE);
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

        (*this).base.vptr = rt::table!(SCOPE_VTABLE);
        (*this).declarations = UnorderedMapDeclarable::new();

        SpecializationRequester::none(&raw mut (*this).requester);
    }

    #[inline]
    pub unsafe fn lookup_shallow(
        ret: *mut vector<*mut Declarable, allocator<*mut Declarable>>,
        this: *mut Self,
        name: *const QualifiedName,
    ) {
        if !QualifiedName::has_namespace_qualification(name) {
            *ret = vector::<*mut Declarable, allocator<*mut Declarable>>::new_copy_2(
                UnorderedMapDeclarable::index_copy_3(&raw mut (*this).declarations, &raw const (*name).name),
            );
            return;
        }
        let mut child: *mut Self = std::ptr::null_mut::<Self>();
        let range: *mut vector<*mut Declarable, allocator<*mut Declarable>> = UnorderedMapDeclarable::index_copy_3(
            &raw mut (*this).declarations,
            vector::<string, allocator<string>>::front(&raw const (*name).namespace_qualification),
        );
        for declarable in rt::values(
            vector::<*mut Declarable, allocator<*mut Declarable>>::begin_mut(range).__i,
            vector::<*mut Declarable, allocator<*mut Declarable>>::end_mut(range).__i,
        ) {
            let scope: *mut Self = Self::dynamic_cast(declarable);
            if !scope.is_null() {
                if !child.is_null() {
                    {
                        report_error_i8_4::<30, *const string, *const string>(
                            rt::literal(b"ambiguous reference to scope \0"),
                            vector::<string, allocator<string>>::front(&raw const (*name).namespace_qualification),
                        );
                        return rt::nothing();
                    };
                }
                child = scope;
            }
        }
        if child.is_null() {
            *ret = vector::<*mut Declarable, allocator<*mut Declarable>>::new();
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
    pub unsafe fn add_declarable<T: Copy>(this: *mut Self, name: *const string, declarable: *mut T) -> *mut T {
        vector::<*mut Declarable, allocator<*mut Declarable>>::push_back_move_7(
            UnorderedMapDeclarable::index_copy_3(&raw mut (*this).declarations, name),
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

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeVtable {
    pub destroy: unsafe fn(*mut Scope),
    pub delete: unsafe fn(*mut Scope),
    pub type_name: unsafe fn(*const Scope) -> *const i8,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scope) { Scope::destroy(this) }
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Namespace {
    pub base: Scope,
    pub name: string,
}

#[cfg(feature = "torque_base")]
impl Namespace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NamespaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(NAMESPACE_VTABLE);
        string::destroy(&raw mut (*this).name);
        Scope::destroy(this as *mut Scope);
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(Namespace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl Namespace {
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
    pub unsafe fn construct(this: *mut Self, name: *const string) {
        Scope::construct(this as *mut Scope, DeclarableKind::Namespace);

        (*this).base.base.vptr = rt::table!(NAMESPACE_VTABLE);
        (*this).name = string::new_copy(name);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name }
}

pub static NAMESPACE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9NamespaceE",
    SCOPE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceVtable {
    pub destroy: unsafe fn(*mut Namespace),
    pub delete: unsafe fn(*mut Namespace),
    pub type_name: unsafe fn(*const Namespace) -> *const i8,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for Namespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut Namespace) { Namespace::destroy(this) }
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
rt::forward!(Namespace as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);
#[cfg(feature = "torque_base")]
rt::forward!(Namespace as ConstructMove<*const string, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, name: *const string) = Self::construct);

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Declarable,
    pub type_: *const Type,
    pub name: *mut Identifier,
    pub value: OptionalVisitResult,
}

#[cfg(feature = "torque_base")]
impl Value {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(VALUE_VTABLE);
        OptionalVisitResult::destroy(&raw mut (*this).value);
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
        VisitResult::construct_copy(ret, OptionalVisitResult::deref_2(&raw const (*this).value));
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type { (*this).type_ }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *mut VisitResult) {
        OptionalVisitResult::assign_v_visit_result(&raw mut (*this).value, value);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, kind: DeclarableKind, type_: *const Type, name: *mut Identifier) {
        *(this as *mut Declarable) = Declarable::new(kind);

        (*this).base.vptr = rt::table!(VALUE_VTABLE);
        (*this).type_ = type_;
        (*this).name = name;
        (*this).value = OptionalVisitResult::new();
    }
}

pub static VALUE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque5ValueE", DECLARABLE_TYPE_INFO.p()));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueVtable {
    pub destroy: unsafe fn(*mut Value),
    pub delete: unsafe fn(*mut Value),
    pub type_name: unsafe fn(*const Value) -> *const i8,
    pub is_const: unsafe fn(*const Value) -> bool,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Value) { Value::destroy(this) }
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
rt::forward!(Value as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstant {
    pub base: Value,
    pub external_name: string,
    pub body: *mut Expression,
}

#[cfg(feature = "torque_base")]
impl NamespaceConstant {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NamespaceConstantVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(NAMESPACE_CONSTANT_VTABLE);
        string::destroy(&raw mut (*this).external_name);
        Value::destroy(this as *mut Value);
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(NamespaceConstant as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl NamespaceConstant {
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
    pub unsafe fn external_name(this: *const Self) -> *const string { &raw const (*this).external_name }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Expression { (*this).body }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        constant_name: *mut Identifier,
        external_name: *mut string,
        type_: *const Type,
        body: *mut Expression,
    ) {
        Value::construct(this as *mut Value, DeclarableKind::NamespaceConstant, type_, constant_name);

        (*this).base.base.vptr = rt::table!(NAMESPACE_CONSTANT_VTABLE);
        (*this).external_name = string::new_move(external_name);
        (*this).body = body;
    }
}

pub static NAMESPACE_CONSTANT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17NamespaceConstantE", VALUE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantVtable {
    pub destroy: unsafe fn(*mut NamespaceConstant),
    pub delete: unsafe fn(*mut NamespaceConstant),
    pub type_name: unsafe fn(*const NamespaceConstant) -> *const i8,
    pub is_const: unsafe fn(*const NamespaceConstant) -> bool,
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstant {
    pub base: Value,
}

#[cfg(feature = "torque_base")]
impl ExternConstant {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternConstantVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Value::destroy(this as *mut Value); }
}

#[cfg(feature = "torque_base")]
rt::forward!(ExternConstant as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl ExternConstant {
    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"constant".as_ptr() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut Identifier, type_: *const Type, value: *mut string) {
        Value::construct(this as *mut Value, DeclarableKind::ExternConstant, type_, name);

        (*this).base.base.vptr = rt::table!(EXTERN_CONSTANT_VTABLE);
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

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstantVtable {
    pub destroy: unsafe fn(*mut ExternConstant),
    pub delete: unsafe fn(*mut ExternConstant),
    pub type_name: unsafe fn(*const ExternConstant) -> *const i8,
    pub is_const: unsafe fn(*const ExternConstant) -> bool,
}

#[cfg(feature = "torque_base")]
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
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CSA as i32 || number > Self::CCDebug as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable {
    pub base: Scope,
    pub external_name: string,
    pub readable_name: string,
    pub signature: Signature,
    pub returns: usize,
    pub body: optional<*mut Statement>,
}

#[cfg(feature = "torque_base")]
impl Callable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALLABLE_VTABLE);
        Signature::destroy(&raw mut (*this).signature);
        string::destroy(&raw mut (*this).readable_name);
        string::destroy(&raw mut (*this).external_name);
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
    pub unsafe fn external_name(this: *const Self) -> *const string { &raw const (*this).external_name }

    #[inline]
    pub unsafe fn readable_name(this: *const Self) -> *const string { &raw const (*this).readable_name }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const Signature { &raw const (*this).signature }

    #[inline]
    pub unsafe fn is_transitioning(this: *const Self) -> bool { (*Self::signature(this)).transitioning }

    #[inline]
    pub unsafe fn parameter_names(this: *const Self) -> *const NameVector {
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

    #[inline(always)]
    pub unsafe fn dyn_should_be_inlined(this: *const Self, output_type: OutputType) -> bool {
        ((**(this as *const *const CallableVtable)).should_be_inlined)(this, output_type as i32)
    }

    #[inline]
    pub unsafe fn should_be_inlined(this: *const Self, output_type: OutputType) -> bool { false }

    #[inline]
    pub unsafe fn should_generate_external_code(this: *const Self, output_type: OutputType) -> bool {
        !Self::dyn_should_be_inlined(this, output_type)
    }

    #[inline]
    pub unsafe fn prefix_name_for_cc_output(ret: *mut string, name: *const string) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        add_str_copy(ret, c"TqRuntime".as_ptr(), name);
    }

    #[inline]
    pub unsafe fn prefix_name_for_cc_debug_output(ret: *mut string, name: *const string) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        add_str_copy(ret, c"TqDebug".as_ptr(), name);
    }

    #[inline(always)]
    pub unsafe fn dyn_cc_name(ret: *mut string, this: *const Self) {
        ((**(this as *const *const CallableVtable)).cc_name)(ret, this)
    }

    /// Name to use in runtime C++ code.
    #[inline]
    pub unsafe fn cc_name(ret: *mut string, this: *const Self) {
        Self::prefix_name_for_cc_output(ret, Self::external_name(this));
    }

    #[inline(always)]
    pub unsafe fn dyn_cc_debug_name(ret: *mut string, this: *const Self) {
        ((**(this as *const *const CallableVtable)).cc_debug_name)(ret, this)
    }

    /// Name to use in debug C++ code.
    #[inline]
    pub unsafe fn cc_debug_name(ret: *mut string, this: *const Self) {
        Self::prefix_name_for_cc_debug_output(ret, Self::external_name(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: DeclarableKind,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *mut Signature,
        body: optional<*mut Statement>,
    ) {
        Scope::construct(this as *mut Scope, kind);

        (*this).base.base.vptr = rt::table!(CALLABLE_VTABLE);
        (*this).external_name = string::new_move(external_name);

        (*this).readable_name = string::new_move(readable_name);

        Signature::construct_move(&raw mut (*this).signature, signature);
        (*this).returns = 0;
        (*this).body = body;
    }
}

pub static CALLABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque8CallableE",
    SCOPE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
impl rt::Destroy for Callable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Callable) { Callable::destroy(this) }
}

#[cfg(feature = "torque_base")]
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
        should_be_inlined: |p0, p1| unsafe { Callable::should_be_inlined(p0, OutputType::from_raw(p1)) },
        cc_name: Callable::cc_name,
        cc_debug_name: Callable::cc_debug_name,
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Macro {
    pub base: Callable,
    pub used: bool,
    pub supports_tsa: bool,
}

#[cfg(feature = "torque_base")]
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
        for label in rt::each(LabelDeclarationVector::begin(range).__i, LabelDeclarationVector::end(range).__i) {
            for type_ in rt::values(
                TypeVector::begin(&raw const (*label).types).__i,
                TypeVector::end(&raw const (*label).types).__i,
            ) {
                if Type::struct_supertype(type_).to_bool() {
                    return true;
                }
            }
        }
        // Intrinsics that are used internally in Torque and implemented as torque
        // code should be inlined and not generate C++ definitions.
        if *string::index(Callable::readable_name(this as *const Callable), 0) as u8 == b'%' {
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
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                kind,
                {
                    *t.p() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_2.p() = string::new_move(readable_name);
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
        *(this as *mut *const rt::Table) = rt::table!(MACRO_VTABLE);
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

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
impl rt::Destroy for Macro {
    #[inline(always)]
    unsafe fn destroy(this: *mut Macro) { Macro::destroy(this) }
}

#[cfg(feature = "torque_base")]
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
        should_be_inlined: |p0, p1| unsafe { Macro::should_be_inlined(p0, OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

#[cfg(feature = "torque_base")]
rt::forward!(Macro as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacro {
    pub base: Macro,
    pub external_assembler_name: string,
}

#[cfg(feature = "torque_base")]
impl ExternMacro {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternMacroVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(EXTERN_MACRO_VTABLE);
        string::destroy(&raw mut (*this).external_assembler_name);
        Macro::destroy(this as *mut Macro);
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(ExternMacro as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl ExternMacro {
    #[inline]
    pub unsafe fn dynamic_cast_mut(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_extern_macro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const Declarable) -> *const Self {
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
    pub unsafe fn external_assembler_name(this: *const Self) -> *const string {
        &raw const (*this).external_assembler_name
    }

    #[inline]
    pub unsafe fn cc_name(ret: *mut string, this: *const Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_copy(
                ret,
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
                                t.p(),
                                c"TorqueRuntimeMacroShims::".as_ptr(),
                                Self::external_assembler_name(this),
                            );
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
    pub unsafe fn cc_debug_name(ret: *mut string, this: *const Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_copy(
                ret,
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
                                t.p(),
                                c"TorqueDebugMacroShims::".as_ptr(),
                                Self::external_assembler_name(this),
                            );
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
        name: *const string,
        external_assembler_name: *mut string,
        signature: *mut Signature,
    ) {
        rt::ok!(Macro::construct(
            this as *mut Macro,
            DeclarableKind::ExternMacro,
            &mut rt::scoped(string::new_copy(name)).0,
            &mut rt::scoped(string::new_copy(name)).0,
            signature,
            optional::<*mut Statement>::from_nullopt_t_nullopt_t(NULLOPT)
        ));

        *(this as *mut *const rt::Table) = rt::table!(EXTERN_MACRO_VTABLE);
        (*this).external_assembler_name = string::new_move(external_assembler_name);
    }
}

pub static EXTERN_MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11ExternMacroE", MACRO_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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
        should_be_inlined: |p0, p1| unsafe { Macro::should_be_inlined(p0 as *const Macro, OutputType::from_raw(p1)) },
        cc_name: ExternMacro::cc_name,
        cc_debug_name: ExternMacro::cc_debug_name,
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacro {
    pub base: Callable,
    pub used: bool,
    pub supports_tsa: bool,
    pub exported_to_csa: bool,
}

#[cfg(feature = "torque_base")]
impl TorqueMacro {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TorqueMacroVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Macro::destroy(this as *mut Macro); }
}

#[cfg(feature = "torque_base")]
rt::forward!(TorqueMacro as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl TorqueMacro {
    #[inline]
    pub unsafe fn dynamic_cast_mut(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::is_torque_macro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const Declarable) -> *const Self {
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
    pub unsafe fn cc_name(ret: *mut string, this: *const Self) {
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
    pub unsafe fn cc_debug_name(ret: *mut string, this: *const Self) {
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
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: optional<*mut Statement>,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        rt::ok!(Macro::construct(
            this as *mut Macro,
            kind,
            &mut rt::scoped(string::new_move(external_name)).0,
            &mut rt::scoped(string::new_move(readable_name)).0,
            signature,
            body
        ));

        *(this as *mut *const rt::Table) = rt::table!(TORQUE_MACRO_VTABLE);
        (*this).exported_to_csa = exported_to_csa;
        Declarable::set_is_user_defined(this as *mut Declarable, is_user_defined);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: optional<*mut Statement>,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        rt::ok!(Self::construct_with_kind(
            this,
            DeclarableKind::TorqueMacro,
            &mut rt::scoped(string::new_move(external_name)).0,
            &mut rt::scoped(string::new_move(readable_name)).0,
            signature,
            body,
            is_user_defined,
            exported_to_csa
        ));
    }
}

pub static TORQUE_MACRO_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11TorqueMacroE", MACRO_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
impl rt::Destroy for TorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMacro) { TorqueMacro::destroy(this) }
}

#[cfg(feature = "torque_base")]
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
        should_be_inlined: |p0, p1| unsafe { Macro::should_be_inlined(p0 as *const Macro, OutputType::from_raw(p1)) },
        cc_name: TorqueMacro::cc_name,
        cc_debug_name: TorqueMacro::cc_debug_name,
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Method {
    pub base: TorqueMacro,
    pub aggregate_type: *mut AggregateType,
}

#[cfg(feature = "torque_base")]
impl Method {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MethodVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TorqueMacro::destroy(this as *mut TorqueMacro); }
}

#[cfg(feature = "torque_base")]
rt::forward!(Method as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl Method {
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
            || TypeBase::is_struct_type(*TypeVector::index(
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
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: *mut Statement,
    ) {
        rt::ok!(TorqueMacro::construct_with_kind(
            this as *mut TorqueMacro,
            DeclarableKind::Method,
            &mut rt::scoped(string::new_move(external_name)).0,
            &mut rt::scoped(string::new_move(readable_name)).0,
            signature,
            optional::<*mut Statement>::from_v_ref(body),
            true,
            false
        ));
        *(this as *mut *const rt::Table) = rt::table!(METHOD_VTABLE);
        (*this).aggregate_type = aggregate_type;
    }
}

pub static METHOD_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque6MethodE",
    TORQUE_MACRO_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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
        should_be_inlined: |p0, p1| unsafe { Method::should_be_inlined(p0, OutputType::from_raw(p1)) },
        cc_name: |p0, p1| unsafe { TorqueMacro::cc_name(p0, p1 as *const TorqueMacro) },
        cc_debug_name: |p0, p1| unsafe { TorqueMacro::cc_debug_name(p0, p1 as *const TorqueMacro) },
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin {
    pub base: Callable,
    pub kind: BuiltinKind,
    pub flags: Flags<BuiltinFlag, i32>,
    pub use_counter_name: OptionalStringBasicString,
}

#[cfg(feature = "torque_base")]
impl Builtin {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BuiltinVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(BUILTIN_VTABLE);
        OptionalStringBasicString::destroy(&raw mut (*this).use_counter_name);
        Callable::destroy(this as *mut Callable);
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(Builtin as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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
        external_name: *mut string,
        readable_name: *mut string,
        kind: BuiltinKind,
        flags: Flags<BuiltinFlag, i32>,
        signature: *const Signature,
        use_counter_name: *mut OptionalStringBasicString,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                DeclarableKind::Builtin,
                {
                    *t.p() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_2.p() = string::new_move(readable_name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                body,
            );
        }

        *(this as *mut *const rt::Table) = rt::table!(BUILTIN_VTABLE);
        (*this).kind = kind;
        (*this).flags = flags;
        OptionalStringBasicString::construct_copy(&raw mut (*this).use_counter_name, use_counter_name);
    }
}

pub static BUILTIN_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7BuiltinE",
    CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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
            Callable::should_be_inlined(p0 as *const Callable, OutputType::from_raw(p1))
        },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

#[cfg(feature = "torque_base")]
rt::forward!(Builtin as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunction {
    pub base: Callable,
}

#[cfg(feature = "torque_base")]
impl RuntimeFunction {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RuntimeFunctionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Callable::destroy(this as *mut Callable); }
}

#[cfg(feature = "torque_base")]
rt::forward!(RuntimeFunction as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl RuntimeFunction {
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
    pub unsafe fn construct(this: *mut Self, name: *const string, signature: *const Signature) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                DeclarableKind::RuntimeFunction,
                {
                    *t.p() = string::new_copy(name);
                    t.live()
                },
                {
                    *t_2.p() = string::new_copy(name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                optional::<*mut Statement>::from_nullopt_t_nullopt_t(NULLOPT),
            );
        }
        *(this as *mut *const rt::Table) = rt::table!(RUNTIME_FUNCTION_VTABLE);
    }
}

pub static RUNTIME_FUNCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15RuntimeFunctionE", CALLABLE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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
            Callable::should_be_inlined(p0 as *const Callable, OutputType::from_raw(p1))
        },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

#[cfg(feature = "torque_base")]
rt::forward!(RuntimeFunction as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intrinsic {
    pub base: Callable,
}

#[cfg(feature = "torque_base")]
impl Intrinsic {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IntrinsicVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Callable::destroy(this as *mut Callable); }
}

#[cfg(feature = "torque_base")]
rt::forward!(Intrinsic as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl Intrinsic {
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
    pub unsafe fn construct(this: *mut Self, name: *mut string, signature: *const Signature) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            Callable::construct(
                this as *mut Callable,
                DeclarableKind::Intrinsic,
                {
                    *t.p() = string::new_copy(name);
                    t.live()
                },
                {
                    *t_2.p() = string::new_copy(name);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                optional::<*mut Statement>::from_nullopt_t_nullopt_t(NULLOPT),
            );
        }
        let _part = rt::part(this as *mut Callable);
        *(this as *mut *const rt::Table) = rt::table!(INTRINSIC_VTABLE);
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

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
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
            Callable::should_be_inlined(p0 as *const Callable, OutputType::from_raw(p1))
        },
        cc_name: |p0, p1| unsafe { Callable::cc_name(p0, p1 as *const Callable) },
        cc_debug_name: |p0, p1| unsafe { Callable::cc_debug_name(p0, p1 as *const Callable) },
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeConstraint {
    pub upper_bound: optional<*const Type>,
}

#[cfg(feature = "torque_base")]
impl TypeConstraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { upper_bound: optional::<*const Type>::new_2() } }

    #[inline]
    pub unsafe fn unconstrained() -> Self { Self::new() }

    #[inline]
    pub unsafe fn subtype_constraint(upper_bound: *const Type) -> Self {
        let mut result: Self = Self::new();
        result.upper_bound = optional::<*const Type>::from_v_ref(upper_bound);
        result
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarable<SpecializationType, DeclarationType> {
    pub base: Declarable,
    pub name: string,
    pub generic_declaration: DeclarationType,
    pub specializations: unordered_map<TypeVector, SpecializationType, hash<TypeVector>, equal_to<TypeVector>>,
    pub constraints: OptionalTypeConstraint,
    pub _of: std::marker::PhantomData<SpecializationType>,
}

#[cfg(feature = "torque_base")]
impl<SpecializationType: Copy, T: Copy> GenericDeclarable<SpecializationType, *mut T> {
    #[inline]
    pub unsafe fn add_specialization(
        this: *mut Self,
        type_arguments: *const TypeVector,
        specialization: SpecializationType,
    ) where
        unique_ptr_2<
            __hash_node<__hash_value_type<TypeVector, SpecializationType>, pair<TypeVector, SpecializationType>>,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<TypeVector, SpecializationType>,
                        pair<TypeVector, SpecializationType>,
                    >,
                >,
            >,
        >: rt::Destroy,
        Self: GenericParameters,
        __hash_node<__hash_value_type<TypeVector, SpecializationType>, pair<TypeVector, SpecializationType>>:
            ConstructWithHashExpression<
                    tuple_1<*const TypeVector>,
                    allocator<
                        __hash_node<
                            __hash_value_type<TypeVector, SpecializationType>,
                            pair<TypeVector, SpecializationType>,
                        >,
                    >,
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
                            error::<*mut string, *mut string>(t.p(), OptionalStringBasicString::deref_mut(violation));
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        *unordered_map::<TypeVector, SpecializationType, hash<TypeVector>, equal_to<TypeVector>>::index_copy_3(
            &raw mut (*this).specializations,
            type_arguments,
        ) = specialization;
    }

    #[inline]
    pub unsafe fn get_specialization(
        this: *const Self,
        type_arguments: *const TypeVector,
    ) -> optional<SpecializationType>
    where
        optional<SpecializationType>: New,
    {
        let it: __hash_map_const_iterator<
            __hash_const_iterator<
                *mut __hash_node<
                    __hash_value_type<TypeVector, SpecializationType>,
                    pair<TypeVector, SpecializationType>,
                >,
            >,
        > = unordered_map::<TypeVector, SpecializationType, hash<TypeVector>, equal_to<TypeVector>>::find(
            &raw const (*this).specializations,
            type_arguments,
        );
        if !eq_hash_const_iterator::<TypeVector, SpecializationType>(
            it,
            unordered_map::<TypeVector, SpecializationType, hash<TypeVector>, equal_to<TypeVector>>::end(
                &raw const (*this).specializations,
            ),
        ) {
            return optional::from_v_2((*it.arrow()).second);
        }
        <optional<SpecializationType> as New>::new(NULLOPT)
    }

    #[inline]
    pub unsafe fn constraints(this: *mut Self) -> *const vector<TypeConstraint, allocator<TypeConstraint>>
    where
        Self: GenericParameters,
    {
        if !OptionalTypeConstraint::to_bool(&raw const (*this).constraints) {
            {
                rt::temp!(t, vector<TypeConstraint, allocator<TypeConstraint>>);
                OptionalTypeConstraint::assign_v_type_constraint(&raw mut (*this).constraints, {
                    rt::ok!(compute_constraints(
                        t.p(),
                        Declarable::parent_scope(this as *const Declarable),
                        <Self as GenericParameters>::generic_parameters(this)
                    ));
                    t.live()
                });
            }
        }
        OptionalTypeConstraint::deref_mut(&raw mut (*this).constraints)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarableVtable<SpecializationType, DeclarationType> {
    pub destroy: unsafe fn(*mut GenericDeclarable<SpecializationType, DeclarationType>),
    pub delete: unsafe fn(*mut GenericDeclarable<SpecializationType, DeclarationType>),
    pub type_name: unsafe fn(*const GenericDeclarable<SpecializationType, DeclarationType>) -> *const i8,
    pub _of: std::marker::PhantomData<SpecializationType>,
}

pub trait New: Sized {
    unsafe fn new(p1: nullopt_t) -> Self;
}

#[cfg(feature = "torque_base")]
rt::forward!(GenericDeclarable<*const Type, *mut GenericTypeDeclaration> as GenericParameters: generic_parameters(this: *const Self) -> *const crate::lib::vector::GenericParameters = GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::generic_parameters);
#[cfg(feature = "torque_base")]
rt::forward!(GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration> as GenericParameters: generic_parameters(this: *const Self) -> *const crate::lib::vector::GenericParameters = GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters);

#[cfg(feature = "torque_base")]
pub trait GenericParameters: Sized {
    unsafe fn generic_parameters(this: *const Self) -> *const crate::lib::vector::GenericParameters;
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallable {
    pub base: GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
}

#[cfg(feature = "torque_base")]
impl GenericCallable {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const GenericCallableVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::destroy(
            this as *mut GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
        );
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(GenericCallable as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl GenericCallable {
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
        name: *const string,
        generic_declaration: *mut GenericCallableDeclaration,
    ) {
        GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::construct(
            this as *mut GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
            DeclarableKind::GenericCallable,
            name,
            generic_declaration,
        );
        (*this).base.base.vptr = rt::table!(GENERIC_CALLABLE_VTABLE);
    }
}

#[cfg(feature = "torque_base")]
pub static GENERIC_CALLABLE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15GenericCallableE",
        GENERIC_DECLARABLE_2_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallableVtable {
    pub destroy: unsafe fn(*mut GenericCallable),
    pub delete: unsafe fn(*mut GenericCallable),
    pub type_name: unsafe fn(*const GenericCallable) -> *const i8,
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
rt::forward!(GenericCallable as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericType {
    pub base: GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
}

#[cfg(feature = "torque_base")]
impl GenericType {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const GenericTypeVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::destroy(
            this as *mut GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
        );
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(GenericType as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl GenericType {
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
    pub unsafe fn construct(this: *mut Self, name: *const string, generic_declaration: *mut GenericTypeDeclaration) {
        GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::construct(
            this as *mut GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
            DeclarableKind::GenericType,
            name,
            generic_declaration,
        );
        (*this).base.base.vptr = rt::table!(GENERIC_TYPE_VTABLE);
    }
}

#[cfg(feature = "torque_base")]
pub static GENERIC_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque11GenericTypeE",
        GENERIC_DECLARABLE_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeVtable {
    pub destroy: unsafe fn(*mut GenericType),
    pub delete: unsafe fn(*mut GenericType),
    pub type_name: unsafe fn(*const GenericType) -> *const i8,
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
rt::forward!(GenericType as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
impl TypeAlias {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TypeAliasVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Declarable::destroy(this as *mut Declarable); }
}

#[cfg(feature = "torque_base")]
rt::forward!(TypeAlias as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "torque_base")]
impl TypeAlias {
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

        (*this).vptr = rt::table!(TYPE_ALIAS_VTABLE);
        (*this).being_resolved = false;
        (*this).delayed = optional::<*mut TypeDeclaration>::new_2();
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

        (*this).vptr = rt::table!(TYPE_ALIAS_VTABLE);
        (*this).being_resolved = false;
        (*this).delayed = optional::<*mut TypeDeclaration>::from_v_ref(type_);
        (*this).type_ = optional::<*const Type>::new_2();
        (*this).redeclaration = redeclaration;
        (*this).declaration_position = declaration_position;
    }
}

pub static TYPE_ALIAS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9TypeAliasE", DECLARABLE_TYPE_INFO.p()));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasVtable {
    pub destroy: unsafe fn(*mut TypeAlias),
    pub delete: unsafe fn(*mut TypeAlias),
    pub type_name: unsafe fn(*const TypeAlias) -> *const i8,
}

#[cfg(feature = "torque_base")]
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

#[cfg(feature = "torque_base")]
rt::forward!(TypeAlias as DynamicCast: dynamic_cast(declarable: *mut Declarable) -> *mut Self = Self::dynamic_cast);

#[cfg(not(feature = "libv8.so"))]
impl QualifiedName {
    #[cfg(feature = "torque_base")]
    pub unsafe fn parse(ret: *mut Self, mut qualified_name: string_view) {
        rt::scoped!(vector<string, allocator<string>>, qualifications = vector::<string, allocator<string>>::new());
        loop {
            let namespace_delimiter_index: usize = qualified_name.find_str(c"::".as_ptr(), 0);
            if namespace_delimiter_index == usize::MAX {
                break;
            }
            vector::<string, allocator<string>>::emplace_back_string_view_basic_string_view(
                &raw mut qualifications,
                &mut qualified_name.substr(0, namespace_delimiter_index),
            );
            qualified_name = qualified_name.substr(namespace_delimiter_index.wrapping_add(2), usize::MAX);
        }
        *ret = {
            Self::with_namespace_qualification(
                &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut qualifications)).0,
                &mut rt::scoped(string::with_t(qualified_name, rt::zeroed!(allocator<i8>))).0,
            )
        };
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_qualified_name(os: *mut ostream, name: *const QualifiedName) -> *mut ostream {
    for qualifier in rt::each(
        vector::<string, allocator<string>>::begin(&raw const (*name).namespace_qualification).__i,
        vector::<string, allocator<string>>::end(&raw const (*name).namespace_qualification).__i,
    ) {
        print_str(print_string(os, qualifier), c"::".as_ptr());
    }
    print_string(os, &raw const (*name).name)
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_callable(os: *mut ostream, m: *const Callable) -> *mut ostream {
    print_str(print_string(print_str(os, c"callable ".as_ptr()), Callable::readable_name(m)), c"(".as_ptr());
    if (*Callable::signature(m)).implicit_count != 0 {
        print_str(os, c"implicit ".as_ptr());
        rt::scoped!(
            TypeVector,
            implicit_parameter_types = TypeVector::with_first_first_type(
                TypeVector::begin(&raw const (*Callable::signature(m)).parameter_types.types),
                TypeVector::begin(&raw const (*Callable::signature(m)).parameter_types.types)
                    .add((*Callable::signature(m)).implicit_count as isize)
            )
        );
        print_str(rt::ok!(print_type_vector(os, &raw const implicit_parameter_types)), c")(".as_ptr());
        rt::scoped!(
            TypeVector,
            explicit_parameter_types = TypeVector::with_first_first_type(
                TypeVector::begin(&raw const (*Callable::signature(m)).parameter_types.types)
                    .add((*Callable::signature(m)).implicit_count as isize),
                TypeVector::end(&raw const (*Callable::signature(m)).parameter_types.types)
            )
        );
        rt::ok!(print_type_vector(os, &raw const explicit_parameter_types));
    } else {
        rt::ok!(print_parameter_types(os, &raw const (*Callable::signature(m)).parameter_types));
    }
    rt::ok!(print_type(print_str(os, c"): ".as_ptr()), (*Callable::signature(m)).return_type));
    os
}

#[cfg(feature = "torque_base")]
rt::forward!(*mut ostream as PrintType<Callable>: print_type(os: Self, m: *const Callable) -> Self = print_callable);

#[cfg(feature = "torque_base")]
pub unsafe fn print_builtin(os: *mut ostream, b: *const Builtin) -> *mut ostream {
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

#[cfg(feature = "torque_base")]
pub unsafe fn print_runtime_function(os: *mut ostream, b: *const RuntimeFunction) -> *mut ostream {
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

#[cfg(feature = "torque_base")]
pub unsafe fn print_generic_callable(os: *mut ostream, g: *const GenericCallable) -> *mut ostream {
    print_str(
        print_string(
            print_str(os, c"generic ".as_ptr()),
            GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                g as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
            ),
        ),
        c"<".as_ptr(),
    );
    print_comma_separated_list_with_transform::<GenericParameter, PrintGenericCallableClosure>(
        os,
        GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters(
            g as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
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

#[cfg(not(feature = "libv8.so"))]
impl PrintGenericCallableClosure {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, identifier: *const GenericParameter) {
        *ret = string::new_copy(&raw const (*(*identifier).name).value);
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(PrintGenericCallableClosure as Call<GenericParameter>: call(ret: *mut string, this: *const Self, identifier: *const GenericParameter) = Self::call);

#[cfg(feature = "torque_base")]
impl SpecializationRequester {
    pub unsafe fn construct(this: *mut Self, position: SourcePosition, mut s: *mut Scope, name: *mut string) {
        (*this).position = position;
        (*this).name = string::new_move(name);

        // Skip scopes that are not related to template specializations, they might be
        // stack-allocated and not live for long enough.
        while !s.is_null() && Self::is_none(Scope::get_specialization_requester(s)) {
            s = Declarable::parent_scope(s as *const Declarable);
        }
        (*this).scope = s;
    }
}

#[cfg(feature = "torque_base")]
impl Scope {
    pub unsafe fn lookup(
        ret: *mut vector<*mut Declarable, allocator<*mut Declarable>>,
        this: *mut Self,
        name: *const QualifiedName,
    ) {
        if !vector::<string, allocator<string>>::empty(&raw const (*name).namespace_qualification)
            && string::empty(vector::<string, allocator<string>>::index(&raw const (*name).namespace_qualification, 0))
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
        *ret = vector::<*mut Declarable, allocator<*mut Declarable>>::new();
        let _result = rt::guard(ret);
        if !Declarable::parent_scope(this as *const Declarable).is_null() {
            {
                rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
                vector::<*mut Declarable, allocator<*mut Declarable>>::assign_move_move_2(ret, {
                    rt::ok!(Self::lookup(t.p(), Declarable::parent_scope(this as *const Declarable), name));
                    t.live()
                });
            }
        }
        {
            let mut range = rt::room!(vector<*mut Declarable, allocator<*mut Declarable>>);
            rt::ok!(Self::lookup_shallow(&raw mut range, this, name));
            let _range = rt::guard(&raw mut range);
            for declarable in rt::values(
                vector::<*mut Declarable, allocator<*mut Declarable>>::begin_mut(&raw mut range).__i,
                vector::<*mut Declarable, allocator<*mut Declarable>>::end_mut(&raw mut range).__i,
            ) {
                vector::<*mut Declarable, allocator<*mut Declarable>>::push_back_copy_5(ret, declarable);
            }
        }
        core::mem::forget(_result);
    }
}

#[cfg(feature = "torque_base")]
impl TypeConstraint {
    pub unsafe fn is_violated(ret: *mut OptionalStringBasicString, this: *const Self, type_: *const Type) {
        if (*this).upper_bound.to_bool()
            && !Type::dyn_is_subtype_of(type_, *optional::<*const Type>::deref(&raw const (*this).upper_bound))
        {
            if TypeBase::is_top_type(type_ as *const TypeBase) {
                *ret = {
                    rt::temp!(t, string);
                    OptionalStringBasicString::from_v_string({
                        TopType::reason(t.p(), TopType::cast(type_ as *const TypeBase));
                        t.live()
                    })
                };
                return;
            } else {
                *ret = {
                    rt::temp!(t, string);
                    OptionalStringBasicString::from_v({
                        rt::ok!(to_string_type_type_type::<10, 21>(
                            t.p(),
                            rt::literal(b"expected \0"),
                            type_,
                            rt::literal(b" to be a subtype of \0"),
                            *optional::<*const Type>::deref(&raw const (*this).upper_bound)
                        ));
                        t.live()
                    })
                };
                return;
            }
        }
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn find_constraint_violation(
    ret: *mut OptionalStringBasicString,
    types: *const TypeVector,
    constraints: *const vector<TypeConstraint, allocator<TypeConstraint>>,
) {
    let mut i: usize = 0;
    while i < TypeVector::size(types) {
        {
            rt::local!(violation, OptionalStringBasicString);
            rt::ok!(TypeConstraint::is_violated(
                violation,
                vector::<TypeConstraint, allocator<TypeConstraint>>::index(constraints, i),
                *TypeVector::index(types, i)
            ));
            let _violation = rt::guard(violation);
            if OptionalStringBasicString::to_bool(violation) {
                *ret = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    OptionalStringBasicString::from_v({
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(
                                    t.p(),
                                    c"Could not instantiate generic, ".as_ptr(),
                                    OptionalStringBasicString::deref_mut(violation),
                                );
                                t.live()
                            },
                            c".".as_ptr(),
                        );
                        t_2.live()
                    })
                };
                return;
            }
        }
        i += 1;
    }
    *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

#[cfg(feature = "torque_base")]
pub unsafe fn compute_constraints(
    ret: *mut vector<TypeConstraint, allocator<TypeConstraint>>,
    scope: *mut Scope,
    parameters: *const crate::lib::vector::GenericParameters,
) {
    rt::local!(scope_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
    ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5(scope_scope, scope);
    let _scope_scope = rt::guard(scope_scope);
    *ret = vector::<TypeConstraint, allocator<TypeConstraint>>::new();
    let _result = rt::guard(ret);
    for parameter in rt::each(
        crate::lib::vector::GenericParameters::begin(parameters).__i,
        crate::lib::vector::GenericParameters::end(parameters).__i,
    ) {
        if (*parameter).constraint.to_bool() {
            vector::<TypeConstraint, allocator<TypeConstraint>>::push_back_move_7(
                ret,
                TypeConstraint::subtype_constraint(rt::ok!(TypeVisitor::compute_type(
                    *optional::<*mut TypeExpression>::deref(&raw const (*parameter).constraint)
                ))),
            );
        } else {
            vector::<TypeConstraint, allocator<TypeConstraint>>::push_back_move_7(ret, TypeConstraint::unconstrained());
        }
    }
    core::mem::forget(_result);
}

#[cfg(feature = "torque_base")]
impl GenericCallable {
    pub unsafe fn infer_specialization_types(
        ret: *mut TypeArgumentInference,
        this: *mut Self,
        explicit_specialization_types: *const TypeVector,
        arguments: *const VectorTypePtr,
    ) {
        let parameters = &raw const (*GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
            this as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
        ))
        .parameters
        .types;
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5(
            generic_scope,
            Declarable::parent_scope(this as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        rt::ok!(TypeArgumentInference::construct(
            ret,
            GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters(
                this as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>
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
                    rt::temp!(t, TypeVector);
                    rt::ok!(find_constraint_violation(
                        violation,
                        {
                            TypeArgumentInference::get_result(t.p(), ret);
                            t.live()
                        },
                        rt::ok!(GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::constraints(
                            this as *mut GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>
                        ))
                    ));
                }
                let _violation = rt::guard(violation);
                if OptionalStringBasicString::to_bool(violation) {
                    TypeArgumentInference::fail(
                        ret,
                        &mut rt::scoped(string::new_copy(OptionalStringBasicString::deref_mut(violation))).0,
                    );
                }
            }
        }
        core::mem::forget(_inference);
    }

    pub unsafe fn callable_body(this: *mut Self) -> optional<*mut Statement> {
        let macro_decl: *mut TorqueMacroDeclaration = TorqueMacroDeclaration::dynamic_cast(GenericDeclarable::<
            *mut Callable,
            *mut GenericCallableDeclaration,
        >::declaration(
            this as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
        ) as *mut AstNode);
        if !macro_decl.is_null() {
            (*macro_decl).body
        } else {
            let builtin_decl: *mut TorqueBuiltinDeclaration = TorqueBuiltinDeclaration::dynamic_cast(
                GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
                    this as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
                ) as *mut AstNode,
            );
            if !builtin_decl.is_null() {
                (*builtin_decl).body
            } else {
                optional::<*mut Statement>::from_nullopt_t_nullopt_t(NULLOPT)
            }
        }
    }
}

#[cfg(feature = "torque_base")]
impl Namespace {
    pub unsafe fn is_default_namespace(this: *const Self) -> bool {
        this == GlobalContext::get_default_namespace() as *const Self
    }

    pub unsafe fn is_test_namespace(this: *const Self) -> bool { eq_str(Self::name(this), *TEST_NAMESPACE_NAME.p()) }
}

#[cfg(feature = "torque_base")]
impl TypeAlias {
    pub unsafe fn resolve(this: *const Self) -> *const Type {
        if !(*(this as *mut Self)).type_.to_bool() {
            rt::local!(scope_activator, ContextualVariableScope<CurrentScope, *mut Scope>);
            ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5(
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
                rt::local!(s, stringstream);
                stringstream::construct(s);
                let _s = rt::guard(s);
                print_str(
                    print_string(
                        print_str(
                            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"Cannot create type ".as_ptr(),
                        ),
                        &raw const (*(*decl).name).value,
                    ),
                    c" due to circular dependencies.".as_ptr(),
                );
                {
                    rt::temp!(t, string);
                    {
                        report_error::<*mut string, string>({
                            stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            (*(this as *mut Self)).type_ =
                optional::<*const Type>::from_v(rt::ok!(TypeVisitor::compute_type_type_declaration(
                    decl,
                    &mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0,
                    std::ptr::null_mut::<Scope>()
                )));
        }
        *optional::<*const Type>::deref_mut(&raw mut (*(this as *mut Self)).type_)
    }
}
