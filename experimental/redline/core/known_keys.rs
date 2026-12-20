// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/known_keys.cc

use crate::experimental::redline::core_::builder::{Builder, JsType, KnownKey};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, AssignmentExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression, Expression,
    ExpressionStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier, MemberExpression,
    MethodDefinition, MethodKind, NewExpression, Node, NumericLiteral, ObjectExpression, Property, PropertyDefinition,
    PropertyKind, RestElement, Statement, StringLiteral, ThisExpression, VariableDeclarator,
};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::third_party::libc__::src::src::string::to_string_isize;

pub static KNOWN_KEYS_MAX_CLASS_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_known_keys_max_class_depth() {
    Tunable::construct(
        KNOWN_KEYS_MAX_CLASS_DEPTH.p(),
        string_view::of(c"codegen.known_keys.max_class_depth"),
        8.0,
        0.0,
        64.0,
        string_view::of(c"most superclasses whose members count as known keys of a class and of its instances"),
    );
}

/// The number of parameters before a rest parameter.
pub unsafe fn arity(fn_: *const FunctionData) -> i32 {
    if fn_.is_null() {
        return -1;
    }
    let mut n: i32 = 0;
    let mut begin = vector::<*mut Expression, allocator<*mut Expression>>::begin(&raw const (*fn_).params);
    let end = vector::<*mut Expression, allocator<*mut Expression>>::end(&raw const (*fn_).params);
    while !eq_wrap_iter_wrap_iter::<*mut Expression>(begin, end) {
        let param = *begin.deref() as *const Expression;
        if (*param).base.is::<{ RestElement::KIND as u8 }>() {
            break;
        }
        n = n.wrapping_add(1);
        __wrap_iter::<*const *mut Expression>::inc(&raw mut begin);
    }
    n
}

/// Adds the keys of the `this.<name> = value` statements at the top level of
/// the body of `fn`.
pub unsafe fn add_this_stores(
    tree: *mut Tree,
    fn_: *const FunctionData,
    on_instance: bool,
    keys: *mut vector<KnownKey, allocator<KnownKey>>,
) {
    if fn_.is_null() || (*fn_).body.is_null() {
        return;
    }
    let mut begin = vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*(*fn_).body).body);
    let end = vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*(*fn_).body).body);
    while !eq_wrap_iter::<*mut Statement>(begin, end) {
        'next: {
            let statement = *begin.deref() as *const Statement;
            let expression =
                Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(statement as *const Node);
            if expression.is_null() {
                break 'next;
            }
            let assign = Node::as_mut::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>(
                (*expression).expression as *mut Node,
            ) as *const AssignmentExpression;
            if assign.is_null() || !matches!((*assign).op, AssignOp::Assign) {
                break 'next;
            }
            let member = Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>((*assign).left as *mut Node)
                as *const MemberExpression;
            if member.is_null() || !(*(*member).object).base.is::<{ ThisExpression::KIND as u8 }>() {
                break 'next;
            }
            let name = key_name(tree, (*member).property, (*member).computed);
            if !name.empty() {
                add_known_key(
                    keys,
                    &KnownKey { name, type_: Builder::guess_type((*assign).right), arity: -1, on_instance },
                );
            }
        }
        __wrap_iter::<*mut *mut Statement>::inc(&raw mut begin);
    }
}

/// The class that `binding` names, or nullptr.
pub unsafe fn class_of_binding(binding: *const Binding) -> *const ClassData {
    let declaration = (*binding).declaration;
    if declaration.is_null() {
        return std::ptr::null::<ClassData>();
    }
    let cls = Node::as_mut::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>(declaration);
    if !cls.is_null() {
        return if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data };
    }
    let cls = Node::as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>(declaration);
    if !cls.is_null() {
        return if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data };
    }
    let declarator = Node::as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>(declaration);
    if !declarator.is_null() {
        if (*declarator).target == (*binding).identifier as *mut Expression && !(*declarator).init.is_null() {
            let p_ = Node::as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>((*declarator).init as *mut Node);
            return if p_.is_null() {
                std::ptr::null_mut::<ClassData>()
            } else {
                rt::base_after::<Expression, _, _>(p_)
            };
        }
    }
    std::ptr::null::<ClassData>()
}

/// Adds the keys of `cls` and of its superclasses that the program declares.
/// The keys of a subclass replace the keys of its superclasses.
pub unsafe fn add_class_chain_keys(
    builder: *mut Builder,
    mut cls: *const ClassData,
    keys: *mut vector<KnownKey, allocator<KnownKey>>,
) {
    let mut depth: i32 = 0;
    while !cls.is_null() && depth <= Tunable::as_int(KNOWN_KEYS_MAX_CLASS_DEPTH.p()) {
        {
            rt::scoped!(vector<KnownKey, allocator<KnownKey>>, own = vector::<KnownKey, allocator<KnownKey>>::new());
            add_class_keys(Builder::tree(builder), (*cls).body, &raw mut own);
            for key in rt::each(
                vector::<KnownKey, allocator<KnownKey>>::begin_mut(&raw mut own).__i,
                vector::<KnownKey, allocator<KnownKey>>::end_mut(&raw mut own).__i,
            ) {
                let mut shadowed = false;
                for known in rt::each(
                    vector::<KnownKey, allocator<KnownKey>>::begin_mut(keys).__i,
                    vector::<KnownKey, allocator<KnownKey>>::end_mut(keys).__i,
                ) {
                    shadowed =
                        shadowed || (eq((*known).name, (*key).name) && (*known).on_instance == (*key).on_instance);
                }
                if !shadowed {
                    vector::<KnownKey, allocator<KnownKey>>::push_back_copy_6(keys, key);
                }
            }
            let super_name = if !(*cls).super_class.is_null() {
                Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*cls).super_class as *mut Node)
            } else {
                std::ptr::null_mut::<Identifier>()
            } as *const Identifier;
            let super_binding = if !super_name.is_null() {
                ScopeAnalysis::binding_of(Builder::scopes(builder), super_name)
            } else {
                std::ptr::null_mut::<Binding>()
            } as *const Binding;
            cls =
                if !super_binding.is_null() { class_of_binding(super_binding) } else { std::ptr::null::<ClassData>() };
        }
        depth = depth.wrapping_add(1);
    }
}

// The property keys that the program text gives a value: the keys of an
// object literal, the members of a class and the stores `x.p = v`. The
// Builder derives BindingInfo::keys with these functions, and generators
// record the keys of the values that they declare.

/// The name of a property key that is not computed or that is a literal: an
/// identifier, a string or an integer. Empty for other keys, for example
/// private names. Interns the name in `tree`.
pub unsafe fn key_name(tree: *mut Tree, key: *const Expression, computed: bool) -> string_view {
    if key.is_null() {
        return string_view::new();
    }
    let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(key as *const Node);
    if !id.is_null() {
        return if computed { string_view::new() } else { (*id).name };
    }
    let text = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(key as *const Node);
    if !text.is_null() {
        return Tree::intern(tree, string::to_string_view(&raw const (*text).value));
    }
    let number = Node::as_::<NumericLiteral, { NumericLiteral::KIND as u8 }>(key as *const Node);
    if !number.is_null() {
        let value = (*number).value;
        // Integers only: they are the names that the printer and the parser
        // agree on without a number-to-string conversion.
        if value >= 0.0 && value < 1e15 && value == rt::math::floor(value) {
            return {
                rt::temp!(t, string);
                to_string_isize(t.p(), rt::f64_to_isize(value));
                Tree::intern(tree, string::to_string_view(t.live()))
            };
        }
    }
    string_view::new()
}

/// Adds `key` to `keys`. A key that is already there takes the type of the
/// later fact: the type of the last store is the type of the property.
pub unsafe fn add_known_key(keys: *mut vector<KnownKey, allocator<KnownKey>>, key: *const KnownKey) {
    for known in rt::each(
        vector::<KnownKey, allocator<KnownKey>>::begin_mut(keys).__i,
        vector::<KnownKey, allocator<KnownKey>>::end_mut(keys).__i,
    ) {
        if eq((*known).name, (*key).name) && (*known).on_instance == (*key).on_instance {
            (*known).type_ = (*key).type_;
            (*known).arity = (*key).arity;
            return;
        }
    }
    vector::<KnownKey, allocator<KnownKey>>::push_back_copy_6(keys, key);
}

/// Adds the keys of an object literal.
pub unsafe fn add_object_literal_keys(
    tree: *mut Tree,
    object: *const ObjectExpression,
    keys: *mut vector<KnownKey, allocator<KnownKey>>,
) {
    let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*object).properties);
    let end = vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*object).properties);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        'next: {
            let node = *begin.deref() as *const Node;
            let property = Node::as_::<Property, { Property::KIND as u8 }>(node);
            if property.is_null() {
                // a spread
                break 'next;
            }
            let name = key_name(tree, (*property).key, (*property).computed);
            // `__proto__: v` sets the prototype and makes no property.
            if name.empty() || (eq(name, string_view::of(c"__proto__")) && !(*property).computed) {
                break 'next;
            }
            if (*property).method {
                let p_ = Node::as_mut::<FunctionExpression, { FunctionExpression::KIND as u8 }>(
                    (*property).value as *mut Node,
                );
                add_known_key(
                    keys,
                    &KnownKey {
                        name,
                        type_: JsType::Function,
                        arity: arity(if p_.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            rt::base_after::<Expression, _, _>(p_)
                        }),
                        on_instance: false,
                    },
                );
            } else if !matches!((*property).property_kind, PropertyKind::Init) {
                add_known_key(keys, &KnownKey { name, type_: JsType::Unknown, arity: -1, on_instance: false });
            } else {
                add_known_key(
                    keys,
                    &KnownKey { name, type_: Builder::guess_type((*property).value), arity: -1, on_instance: false },
                );
            }
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
}

/// Adds the public keys of a class: static keys, and the keys of its
/// instances (on_instance), with the `this.x = v` stores of its constructor.
pub unsafe fn add_class_keys(
    tree: *mut Tree,
    body: *const ClassBody,
    keys: *mut vector<KnownKey, allocator<KnownKey>>,
) {
    let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*body).members);
    let end = vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        'next: {
            let member = *begin.deref() as *const Node;
            let field = Node::as_::<PropertyDefinition, { PropertyDefinition::KIND as u8 }>(member);
            if !field.is_null() {
                let name = key_name(tree, (*field).key, (*field).computed);
                if !name.empty() {
                    // A field without an initializer holds undefined.
                    add_known_key(
                        keys,
                        &KnownKey {
                            name,
                            type_: if !(*field).value.is_null() {
                                Builder::guess_type((*field).value)
                            } else {
                                JsType::Nullish
                            },
                            arity: -1,
                            on_instance: !(*field).is_static,
                        },
                    );
                }
                break 'next;
            }
            let method = Node::as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>(member);
            if method.is_null() {
                // a static block
                break 'next;
            }
            if matches!((*method).method_kind, MethodKind::Constructor) {
                add_this_stores(
                    tree,
                    if (*method).value.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        rt::base_after::<Expression, _, _>((*method).value)
                    },
                    true,
                    keys,
                );
                break 'next;
            }
            let name = key_name(tree, (*method).key, (*method).computed);
            if name.empty() {
                break 'next;
            }
            if matches!((*method).method_kind, MethodKind::Method) {
                add_known_key(
                    keys,
                    &KnownKey {
                        name,
                        type_: JsType::Function,
                        arity: arity(if (*method).value.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            rt::base_after::<Expression, _, _>((*method).value)
                        }),
                        on_instance: !(*method).is_static,
                    },
                );
            } else {
                add_known_key(
                    keys,
                    &KnownKey { name, type_: JsType::Unknown, arity: -1, on_instance: !(*method).is_static },
                );
            }
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
}

/// Adds to `keys` the keys of the instances of a class. These are the keys
/// of `class_keys` that are on_instance. The copies are not on_instance.
pub unsafe fn add_instance_keys(
    class_keys: *const vector<KnownKey, allocator<KnownKey>>,
    keys: *mut vector<KnownKey, allocator<KnownKey>>,
) {
    for key in rt::each(
        vector::<KnownKey, allocator<KnownKey>>::begin(class_keys).__i,
        vector::<KnownKey, allocator<KnownKey>>::end(class_keys).__i,
    ) {
        if (*key).on_instance {
            let mut own = *key;
            own.on_instance = false;
            add_known_key(keys, &raw const own);
        }
    }
}

/// The keys of the value of `binding`, derived from the program text. They
/// come from its initializer (an object literal, a class or `new C(...)` of
/// a known class) and from the stores `binding.p = v`.
pub unsafe fn derive_known_keys(
    builder: *mut Builder,
    binding: *const Binding,
    keys: *mut vector<KnownKey, allocator<KnownKey>>,
) {
    let tree = Builder::tree(builder);
    let cls = class_of_binding(binding);
    if !cls.is_null() {
        add_class_chain_keys(builder, cls, keys);
    } else if !(*binding).declaration.is_null() {
        let declarator = Node::as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*binding).declaration)
            as *const VariableDeclarator;
        let init = if !declarator.is_null() && (*declarator).target == (*binding).identifier as *mut Expression {
            (*declarator).init
        } else {
            std::ptr::null_mut::<Expression>()
        } as *const Expression;
        if !init.is_null() {
            let object = Node::as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>(init as *const Node);
            if !object.is_null() {
                add_object_literal_keys(tree, object, keys);
            } else {
                let construct = Node::as_::<NewExpression, { NewExpression::KIND as u8 }>(init as *const Node);
                if !construct.is_null() {
                    let callee =
                        Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*construct).callee as *mut Node)
                            as *const Identifier;
                    let target = if !callee.is_null() {
                        ScopeAnalysis::binding_of(Builder::scopes(builder), callee)
                    } else {
                        std::ptr::null_mut::<Binding>()
                    } as *const Binding;
                    if !target.is_null() {
                        let target_class = class_of_binding(target);
                        if !target_class.is_null() {
                            rt::scoped!(vector<KnownKey, allocator<KnownKey>>, class_keys = vector::<KnownKey, allocator<KnownKey>>::new());
                            add_class_chain_keys(builder, target_class, &raw mut class_keys);
                            add_instance_keys(&raw const class_keys, keys);
                        } else if !(*target).declaration.is_null() {
                            // A constructor function: its `this.x = v` stores.
                            let p_ = Node::as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(
                                (*target).declaration,
                            );
                            add_this_stores(
                                tree,
                                if p_.is_null() {
                                    std::ptr::null_mut::<FunctionData>()
                                } else {
                                    rt::base_after::<Statement, _, _>(p_)
                                },
                                false,
                                keys,
                            );
                        }
                    }
                }
            }
        }
    }
    // The stores `binding.p = v` anywhere in the program.
    for reference in rt::values(
        vector::<*mut Identifier, allocator<*mut Identifier>>::begin(&raw const (*binding).references).__i,
        vector::<*mut Identifier, allocator<*mut Identifier>>::end(&raw const (*binding).references).__i,
    ) {
        let parent = Builder::parent_of(builder, &raw mut (*reference).base.base);
        let member: *mut MemberExpression = if !parent.is_null() {
            Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>(parent)
        } else {
            std::ptr::null_mut::<MemberExpression>()
        };
        if member.is_null() || (*member).object != reference as *mut Expression {
            continue;
        }
        let grandparent = Builder::parent_of(builder, &raw mut (*member).base.base);
        let assign: *mut AssignmentExpression = if !grandparent.is_null() {
            Node::as_mut::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>(grandparent)
        } else {
            std::ptr::null_mut::<AssignmentExpression>()
        };
        if assign.is_null() || (*assign).left != member as *mut Expression {
            continue;
        }
        let name = key_name(tree, (*member).property, (*member).computed);
        if !name.empty() {
            add_known_key(
                keys,
                &KnownKey {
                    name,
                    type_: if matches!((*assign).op, AssignOp::Assign) {
                        Builder::guess_type((*assign).right)
                    } else {
                        JsType::Unknown
                    },
                    arity: -1,
                    on_instance: false,
                },
            );
        }
    }
}
