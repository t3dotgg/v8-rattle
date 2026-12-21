// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/ast_builder.cc

use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement, CallExpression,
    ChainExpression, ClassData, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement,
    DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement,
    FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, LabeledStatement,
    LogicalExpression, LogicalOp, MemberExpression, MetaProperty, MetaPropertyKind, MethodDefinition, MethodKind,
    NativeCallExpression, NewExpression, Node, NullLiteral, NumericLiteral, ObjectExpression, PrivateIdentifier,
    Property, PropertyDefinition, PropertyKind, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression,
    SpreadElement, Statement, StringLiteral, SwitchCase, SwitchStatement, TemplateLiteral, ThisExpression,
    ThrowStatement, TryStatement, UnaryExpression, UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration,
    VariableKind, WhileStatement, YieldExpression, walk,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::string::{add_string, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn id(t: Ptr<Tree>, name: string_view) -> Ptr<Identifier> {
    let id = t.make_identifier(-1, -1);
    id.m().name = t.intern(name);
    id
}

pub unsafe fn num(t: Ptr<Tree>, value: f64) -> Ptr<NumericLiteral> {
    let n = t.make_numeric_literal(-1, -1);
    n.m().value = value;
    n
}

pub unsafe fn str_(t: Ptr<Tree>, value: string_view) -> Ptr<StringLiteral> {
    let s = t.make_string_literal(-1, -1);
    s.value.assign_move(Ptr::to(&mut rt::scoped(string::with_string_view(value, rt::zeroed!(allocator<i8>))).0));
    s
}

pub unsafe fn bool_(t: Ptr<Tree>, value: bool) -> Ptr<BooleanLiteral> {
    let b = t.make_boolean_literal(-1, -1);
    b.m().value = value;
    b
}

pub unsafe fn null(t: Ptr<Tree>) -> Ptr<NullLiteral> { t.make_null_literal(-1, -1) }

pub unsafe fn undefined(t: Ptr<Tree>) -> Ptr<Identifier> { id(t, string_view::of(c"undefined")) }

/// without 'n'
pub unsafe fn bigint(t: Ptr<Tree>, digits: string_view) -> Ptr<BigIntLiteral> {
    let b = t.make_bigint_literal(-1, -1);
    {
        rt::scoped!(string, t_2 = string::with_string_view(digits, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = add_string(t_2.p(), c"n".p()));
        b.m().raw = t.intern(t_3.to_basic_string_view());
    }
    b
}

pub unsafe fn regexp(t: Ptr<Tree>, pattern: string_view, flags: string_view) -> Ptr<RegExpLiteral> {
    let r = t.make_regexp_literal(-1, -1);
    r.m().pattern = t.intern(pattern);
    r.m().regexp_flags = t.intern(flags);
    r
}

pub unsafe fn this_(t: Ptr<Tree>) -> Ptr<ThisExpression> { t.make_this_expression(-1, -1) }

pub unsafe fn new_target(t: Ptr<Tree>) -> Ptr<MetaProperty> {
    let m = t.make_meta_property(-1, -1);
    m.m().meta_kind = MetaPropertyKind::NewTarget;
    m
}

pub unsafe fn template(
    t: Ptr<Tree>,
    strings: Ptr<vector<string_view, allocator<string_view>>>,
    expressions: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<TemplateLiteral> {
    let tl = t.make_template_literal(-1, -1);
    let mut i: usize = 0;
    while i < strings.size() {
        let e = t.make_template_element(-1, -1);
        e.m().raw = t.intern(*strings.index_mut(i));
        e.cooked.assign_move(Ptr::to(
            &mut rt::scoped(string::with_string_view(*strings.index_mut(i), rt::zeroed!(allocator<i8>))).0,
        ));
        e.m().tail = i + 1 == strings.size();
        tl.quasis.push_back_copy(e);
        i += 1;
    }
    tl.expressions.assign_move(expressions);
    tl
}

pub unsafe fn array(
    t: Ptr<Tree>,
    elements: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<ArrayExpression> {
    let a = t.make_array_expression(-1, -1);
    a.elements.assign_move(elements);
    a
}

pub unsafe fn object(t: Ptr<Tree>, properties: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>) -> Ptr<ObjectExpression> {
    let o = t.make_object_expression(-1, -1);
    o.properties.assign_move(properties);
    o
}

pub unsafe fn prop(t: Ptr<Tree>, key: string_view, value: Ptr<Expression>) -> Ptr<Property> {
    let p = t.make_property(-1, -1);
    p.m().key = id(t, key).cast();
    p.m().value = value;
    p
}

pub unsafe fn prop_expression(
    t: Ptr<Tree>,
    key: Ptr<Expression>,
    value: Ptr<Expression>,
    computed: bool,
) -> Ptr<Property> {
    let p = t.make_property(-1, -1);
    p.m().key = key;
    p.m().value = value;
    p.m().computed = computed;
    p
}

pub unsafe fn accessor(t: Ptr<Tree>, key: string_view, fn_: Ptr<FunctionExpression>, getter: bool) -> Ptr<Property> {
    let p = prop(t, key, fn_.cast());
    p.m().property_kind = if getter { PropertyKind::Get } else { PropertyKind::Set };
    p
}

pub unsafe fn method(t: Ptr<Tree>, key: string_view, fn_: Ptr<FunctionExpression>) -> Ptr<Property> {
    let p = prop(t, key, fn_.cast());
    p.m().method = true;
    p
}

pub unsafe fn spread(t: Ptr<Tree>, argument: Ptr<Expression>) -> Ptr<SpreadElement> {
    let s = t.make_spread_element(-1, -1);
    s.m().argument = argument;
    s
}

/// `...argument`: a rest parameter, or the rest element of a pattern.
pub unsafe fn rest(t: Ptr<Tree>, argument: Ptr<Expression>) -> Ptr<RestElement> {
    let r = t.make_rest_element(-1, -1);
    r.m().argument = argument;
    r
}

/// `left = right`: a parameter or a pattern element with a default value.
pub unsafe fn with_default(t: Ptr<Tree>, left: Ptr<Expression>, right: Ptr<Expression>) -> Ptr<AssignmentPattern> {
    let p = t.make_assignment_pattern(-1, -1);
    p.m().left = left;
    p.m().right = right;
    p
}

pub unsafe fn unary(t: Ptr<Tree>, op: UnaryOp, argument: Ptr<Expression>) -> Ptr<UnaryExpression> {
    let u = t.make_unary_expression(-1, -1);
    u.m().op = op;
    u.m().argument = argument;
    u
}

pub unsafe fn update(t: Ptr<Tree>, op: UpdateOp, prefix: bool, argument: Ptr<Expression>) -> Ptr<UpdateExpression> {
    let u = t.make_update_expression(-1, -1);
    u.m().op = op;
    u.m().prefix = prefix;
    u.m().argument = argument;
    u
}

pub unsafe fn binary(
    t: Ptr<Tree>,
    op: BinaryOp,
    left: Ptr<Expression>,
    right: Ptr<Expression>,
) -> Ptr<BinaryExpression> {
    let b = t.make_binary_expression(-1, -1);
    b.m().op = op;
    b.m().left = left;
    b.m().right = right;
    b
}

pub unsafe fn logical(
    t: Ptr<Tree>,
    op: LogicalOp,
    left: Ptr<Expression>,
    right: Ptr<Expression>,
) -> Ptr<LogicalExpression> {
    let l = t.make_logical_expression(-1, -1);
    l.m().op = op;
    l.m().left = left;
    l.m().right = right;
    l
}

pub unsafe fn assign(
    t: Ptr<Tree>,
    target: Ptr<Expression>,
    value: Ptr<Expression>,
    op: AssignOp,
) -> Ptr<AssignmentExpression> {
    let a = t.make_assignment_expression(-1, -1);
    a.m().op = op;
    a.m().left = target;
    a.m().right = value;
    a
}

pub unsafe fn cond(
    t: Ptr<Tree>,
    test: Ptr<Expression>,
    consequent: Ptr<Expression>,
    alternate: Ptr<Expression>,
) -> Ptr<ConditionalExpression> {
    let c = t.make_conditional_expression(-1, -1);
    c.m().test = test;
    c.m().consequent = consequent;
    c.m().alternate = alternate;
    c
}

pub unsafe fn seq(
    t: Ptr<Tree>,
    expressions: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<SequenceExpression> {
    let s = t.make_sequence_expression(-1, -1);
    s.expressions.assign_move(expressions);
    s
}

pub unsafe fn member(t: Ptr<Tree>, object: Ptr<Expression>, name: string_view) -> Ptr<MemberExpression> {
    let m = t.make_member_expression(-1, -1);
    m.m().object = object;
    m.m().property = id(t, name).cast();
    m
}

pub unsafe fn index(t: Ptr<Tree>, object: Ptr<Expression>, index: Ptr<Expression>) -> Ptr<MemberExpression> {
    let m = t.make_member_expression(-1, -1);
    m.m().object = object;
    m.m().property = index;
    m.m().computed = true;
    m
}

pub unsafe fn call(
    t: Ptr<Tree>,
    callee: Ptr<Expression>,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<CallExpression> {
    let c = t.make_call_expression(-1, -1);
    c.m().callee = callee;
    c.arguments.assign_move(args);
    c
}

pub unsafe fn call_method(
    t: Ptr<Tree>,
    object: Ptr<Expression>,
    name: string_view,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<CallExpression> {
    call(t, member(t, object, name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args)).0))
}

pub unsafe fn make(
    t: Ptr<Tree>,
    callee: Ptr<Expression>,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<NewExpression> {
    let n = t.make_new_expression(-1, -1);
    n.m().callee = callee;
    n.arguments.assign_move(args);
    n
}

pub unsafe fn native(
    t: Ptr<Tree>,
    name: string_view,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<NativeCallExpression> {
    let n = t.make_native_call_expression(-1, -1);
    n.m().name = t.intern(name);
    n.arguments.assign_move(args);
    n
}

pub unsafe fn await_(t: Ptr<Tree>, argument: Ptr<Expression>) -> Ptr<AwaitExpression> {
    let a = t.make_await_expression(-1, -1);
    a.m().argument = argument;
    a
}

pub unsafe fn yield_(t: Ptr<Tree>, argument: Ptr<Expression>, delegate: bool) -> Ptr<YieldExpression> {
    let y = t.make_yield_expression(-1, -1);
    y.m().argument = argument;
    y.m().delegate = delegate;
    y
}

pub unsafe fn chain(t: Ptr<Tree>, expression: Ptr<Expression>) -> Ptr<ChainExpression> {
    let c = t.make_chain_expression(-1, -1);
    c.m().expression = expression;
    c
}

pub unsafe fn fill_function(
    t: Ptr<Tree>,
    fn_: Ptr<FunctionData>,
    name: string_view,
    params: Ptr<vector<string_view, allocator<string_view>>>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_async: bool,
    is_generator: bool,
) {
    if !name.empty() {
        fn_.m().name = id(t, name);
    }
    for param in rt::values(params.begin_mut().__i, params.end_mut().__i) {
        fn_.params.push_back_move(id(t, param).cast());
    }
    if !body.is_null() {
        fn_.m().body = block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0));
    }
    fn_.m().is_async = is_async;
    fn_.m().is_generator = is_generator;
}

/// Functions. `body` statements are moved into a fresh block.
pub unsafe fn function(
    t: Ptr<Tree>,
    name: string_view,
    params: Ptr<vector<string_view, allocator<string_view>>>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_async: bool,
    is_generator: bool,
) -> Ptr<FunctionExpression> {
    let fn_ = t.make_function_expression(-1, -1);
    fill_function(
        t,
        if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Expression>()).cast() },
        name,
        params,
        body,
        is_async,
        is_generator,
    );
    fn_
}

pub unsafe fn arrow(
    t: Ptr<Tree>,
    params: Ptr<vector<string_view, allocator<string_view>>>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_async: bool,
) -> Ptr<ArrowFunctionExpression> {
    let fn_ = t.make_arrow_function_expression(-1, -1);
    fill_function(
        t,
        if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Expression>()).cast() },
        string_view::new(),
        params,
        body,
        is_async,
        false,
    );
    fn_.m().base_function_data.is_arrow = true;
    fn_
}

pub unsafe fn arrow_expr(
    t: Ptr<Tree>,
    params: Ptr<vector<string_view, allocator<string_view>>>,
    body: Ptr<Expression>,
    is_async: bool,
) -> Ptr<ArrowFunctionExpression> {
    let fn_ = t.make_arrow_function_expression(-1, -1);
    fill_function(
        t,
        if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Expression>()).cast() },
        string_view::new(),
        params,
        Ptr::null(),
        is_async,
        false,
    );
    fn_.m().base_function_data.is_arrow = true;
    fn_.m().base_function_data.expression_body = body;
    fn_
}

pub unsafe fn function_decl(
    t: Ptr<Tree>,
    name: string_view,
    params: Ptr<vector<string_view, allocator<string_view>>>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_async: bool,
    is_generator: bool,
) -> Ptr<FunctionDeclaration> {
    let fn_ = t.make_function_declaration(-1, -1);
    fill_function(
        t,
        if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Statement>()).cast() },
        name,
        params,
        body,
        is_async,
        is_generator,
    );
    fn_
}

pub unsafe fn class_method(
    t: Ptr<Tree>,
    name: string_view,
    fn_: Ptr<FunctionExpression>,
    kind: MethodKind,
    is_static: bool,
) -> Ptr<MethodDefinition> {
    class_method_expression(t, id(t, name).cast(), fn_, kind, is_static)
}

pub unsafe fn class_field(
    t: Ptr<Tree>,
    name: string_view,
    value: Ptr<Expression>,
    is_static: bool,
) -> Ptr<PropertyDefinition> {
    class_field_expression(t, id(t, name).cast(), value, is_static)
}

/// The same with an explicit key node (a PrivateIdentifier for `#name`
/// members, or any expression for computed keys).
pub unsafe fn class_method_expression(
    t: Ptr<Tree>,
    key: Ptr<Expression>,
    fn_: Ptr<FunctionExpression>,
    kind: MethodKind,
    is_static: bool,
) -> Ptr<MethodDefinition> {
    let m = t.make_method_definition(-1, -1);
    m.m().key = key;
    m.m().value = fn_;
    m.m().method_kind = kind;
    m.m().is_static = is_static;
    m
}

pub unsafe fn class_field_expression(
    t: Ptr<Tree>,
    key: Ptr<Expression>,
    value: Ptr<Expression>,
    is_static: bool,
) -> Ptr<PropertyDefinition> {
    let p = t.make_property_definition(-1, -1);
    p.m().key = key;
    p.m().value = value;
    p.m().is_static = is_static;
    p
}

/// name without the '#'
pub unsafe fn private_id(t: Ptr<Tree>, name: string_view) -> Ptr<PrivateIdentifier> {
    let p = t.make_private_identifier(-1, -1);
    p.m().name = t.intern(name);
    p
}

/// `object.#name` (name without the '#').
pub unsafe fn private_member(t: Ptr<Tree>, object: Ptr<Expression>, name: string_view) -> Ptr<MemberExpression> {
    let m = t.make_member_expression(-1, -1);
    m.m().object = object;
    m.m().property = private_id(t, name).cast();
    m
}

pub unsafe fn fill_class(
    t: Ptr<Tree>,
    cls: Ptr<ClassData>,
    name: string_view,
    super_class: Ptr<Expression>,
    members: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
) {
    if !name.empty() {
        cls.m().name = id(t, name);
    }
    cls.m().super_class = super_class;
    cls.m().body = t.make_class_body(-1, -1);
    cls.body.members.assign_move(members);
}

pub unsafe fn class_decl(
    t: Ptr<Tree>,
    name: string_view,
    super_class: Ptr<Expression>,
    members: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
) -> Ptr<ClassDeclaration> {
    let cls = t.make_class_declaration(-1, -1);
    fill_class(t, if cls.is_null() { Ptr::null() } else { cls.base_class_data.p() }, name, super_class, members);
    cls
}

pub unsafe fn class(
    t: Ptr<Tree>,
    name: string_view,
    super_class: Ptr<Expression>,
    members: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
) -> Ptr<ClassExpression> {
    let cls = t.make_class_expression(-1, -1);
    fill_class(t, if cls.is_null() { Ptr::null() } else { cls.base_class_data.p() }, name, super_class, members);
    cls
}

/// Statements.
pub unsafe fn expr_stmt(t: Ptr<Tree>, expression: Ptr<Expression>) -> Ptr<ExpressionStatement> {
    let s = t.make_expression_statement(-1, -1);
    s.m().expression = expression;
    s
}

pub unsafe fn declare(
    t: Ptr<Tree>,
    kind: VariableKind,
    name: string_view,
    init: Ptr<Expression>,
) -> Ptr<VariableDeclaration> {
    let d = t.make_variable_declaration(-1, -1);
    d.m().declaration_kind = kind;
    let declarator = t.make_variable_declarator(-1, -1);
    declarator.m().target = id(t, name).cast();
    declarator.m().init = init;
    d.declarations.push_back_copy(declarator);
    d
}

pub unsafe fn let_(t: Ptr<Tree>, name: string_view, init: Ptr<Expression>) -> Ptr<VariableDeclaration> {
    declare(t, VariableKind::Let, name, init)
}

pub unsafe fn const_(t: Ptr<Tree>, name: string_view, init: Ptr<Expression>) -> Ptr<VariableDeclaration> {
    declare(t, VariableKind::Const, name, init)
}

pub unsafe fn var(t: Ptr<Tree>, name: string_view, init: Ptr<Expression>) -> Ptr<VariableDeclaration> {
    declare(t, VariableKind::Var, name, init)
}

pub unsafe fn block(t: Ptr<Tree>, body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) -> Ptr<BlockStatement> {
    let b = t.make_block_statement(-1, -1);
    b.body.assign_move(body);
    b
}

/// Wraps a statement into a block unless it already is one.
pub unsafe fn as_block(t: Ptr<Tree>, statement: Ptr<Statement>) -> Ptr<BlockStatement> {
    let block = statement.as_mut::<BlockStatement, { BlockStatement::KIND as u8 }>();
    if !block.is_null() {
        return block;
    }
    self::block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[statement]))).0))
}

pub unsafe fn if_(
    t: Ptr<Tree>,
    test: Ptr<Expression>,
    consequent: Ptr<Statement>,
    alternate: Ptr<Statement>,
) -> Ptr<IfStatement> {
    let s = t.make_if_statement(-1, -1);
    s.m().test = test;
    s.m().consequent = consequent;
    s.m().alternate = alternate;
    s
}

pub unsafe fn return_(t: Ptr<Tree>, argument: Ptr<Expression>) -> Ptr<ReturnStatement> {
    let s = t.make_return_statement(-1, -1);
    s.m().argument = argument;
    s
}

pub unsafe fn throw(t: Ptr<Tree>, argument: Ptr<Expression>) -> Ptr<ThrowStatement> {
    let s = t.make_throw_statement(-1, -1);
    s.m().argument = argument;
    s
}

pub unsafe fn for_(
    t: Ptr<Tree>,
    init: Ptr<Node>,
    test: Ptr<Expression>,
    update: Ptr<Expression>,
    body: Ptr<Statement>,
) -> Ptr<ForStatement> {
    let s = t.make_for_statement(-1, -1);
    s.m().init = init;
    s.m().test = test;
    s.m().update = update;
    s.m().body = body;
    s
}

/// for (let i = 0; i < count; i++) body
pub unsafe fn counted_loop(
    t: Ptr<Tree>,
    counter: string_view,
    count: Ptr<Expression>,
    body: Ptr<Statement>,
) -> Ptr<ForStatement> {
    for_(
        t,
        let_(t, counter, num(t, 0.0).cast()).base.base.p(),
        binary(t, BinaryOp::LessThan, id(t, counter).cast(), count).cast(),
        update(t, UpdateOp::Increment, false, id(t, counter).cast()).cast(),
        body,
    )
}

pub unsafe fn while_(t: Ptr<Tree>, test: Ptr<Expression>, body: Ptr<Statement>) -> Ptr<WhileStatement> {
    let s = t.make_while_statement(-1, -1);
    s.m().test = test;
    s.m().body = body;
    s
}

pub unsafe fn do_while(t: Ptr<Tree>, body: Ptr<Statement>, test: Ptr<Expression>) -> Ptr<DoWhileStatement> {
    let s = t.make_do_while_statement(-1, -1);
    s.m().body = body;
    s.m().test = test;
    s
}

pub unsafe fn for_of(
    t: Ptr<Tree>,
    kind: VariableKind,
    name: string_view,
    iterable: Ptr<Expression>,
    body: Ptr<Statement>,
    is_await: bool,
) -> Ptr<ForOfStatement> {
    let s = t.make_for_of_statement(-1, -1);
    s.m().left = declare(t, kind, name, Ptr::null()).base.base.p();
    s.m().right = iterable;
    s.m().body = body;
    s.m().is_await = is_await;
    s
}

pub unsafe fn for_in(
    t: Ptr<Tree>,
    kind: VariableKind,
    name: string_view,
    object: Ptr<Expression>,
    body: Ptr<Statement>,
) -> Ptr<ForInStatement> {
    let s = t.make_for_in_statement(-1, -1);
    s.m().left = declare(t, kind, name, Ptr::null()).base.base.p();
    s.m().right = object;
    s.m().body = body;
    s
}

pub unsafe fn try_(
    t: Ptr<Tree>,
    block: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    catch_param: string_view,
    handler: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    finalizer: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<TryStatement> {
    let s = t.make_try_statement(-1, -1);
    s.m().block = self::block(t, Ptr::to(&mut rt::scoped(vector::new_move(block)).0));
    let clause = t.make_catch_clause(-1, -1);
    if !catch_param.empty() {
        clause.m().param = id(t, catch_param).cast();
    }
    clause.m().body = self::block(t, Ptr::to(&mut rt::scoped(vector::new_move(handler)).0));
    s.m().handler = clause;
    if !finalizer.is_null() {
        s.m().finalizer = self::block(t, Ptr::to(&mut rt::scoped(vector::new_move(finalizer)).0));
    }
    s
}

pub unsafe fn switch(
    t: Ptr<Tree>,
    discriminant: Ptr<Expression>,
    cases: Ptr<vector<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>>,
) -> Ptr<SwitchStatement> {
    let s = t.make_switch_statement(-1, -1);
    s.m().discriminant = discriminant;
    s.cases.assign_move(cases);
    s
}

pub unsafe fn case(
    t: Ptr<Tree>,
    test: Ptr<Expression>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<SwitchCase> {
    let c = t.make_switch_case(-1, -1);
    c.m().test = test;
    c.consequent.assign_move(body);
    c
}

pub unsafe fn break_(t: Ptr<Tree>, label: string_view) -> Ptr<BreakStatement> {
    let s = t.make_break_statement(-1, -1);
    if !label.empty() {
        s.m().label = id(t, label);
    }
    s
}

pub unsafe fn continue_(t: Ptr<Tree>, label: string_view) -> Ptr<ContinueStatement> {
    let s = t.make_continue_statement(-1, -1);
    if !label.empty() {
        s.m().label = id(t, label);
    }
    s
}

pub unsafe fn labeled(t: Ptr<Tree>, label: string_view, body: Ptr<Statement>) -> Ptr<LabeledStatement> {
    let s = t.make_labeled_statement(-1, -1);
    s.m().label = id(t, label);
    s.m().body = body;
    s
}

pub unsafe fn empty(t: Ptr<Tree>) -> Ptr<EmptyStatement> { t.make_empty_statement(-1, -1) }

/// Sets the source position of every node in `node`'s subtree to
/// [anchor, anchor] so that textual-order based analyses (TDZ
/// approximation) treat synthesized code as located at `anchor`.
pub unsafe fn anchor(node: Ptr<Node>, anchor: i32) {
    walk(node, move |n: Ptr<Node>| -> bool {
        n.m().start = anchor;
        n.m().end = anchor;
        true
    });
}
