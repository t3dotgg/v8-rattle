// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/ast_builder.cc

use crate::experimental::redline::commands::selftest_selection::Call_2;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement, CallExpression,
    CatchClause, ChainExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression, ConditionalExpression,
    ContinueStatement, DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement,
    ForOfStatement, ForStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement,
    LabeledStatement, LogicalExpression, LogicalOp, MemberExpression, MetaProperty, MetaPropertyKind, MethodDefinition,
    MethodKind, NativeCallExpression, NewExpression, Node, NullLiteral, NumericLiteral, ObjectExpression,
    PrivateIdentifier, Property, PropertyDefinition, PropertyKind, RegExpLiteral, RestElement, ReturnStatement,
    SequenceExpression, SpreadElement, Statement, StringLiteral, SwitchCase, SwitchStatement, TemplateElement,
    TemplateLiteral, ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UnaryOp, UpdateExpression,
    UpdateOp, VariableDeclaration, VariableDeclarator, VariableKind, WhileStatement, YieldExpression, walk,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move_str, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorNodePtrAllocator, VectorStatementPtrAllocator, VectorStringViewAllocator,
    VectorSwitchCase, VectorTemplateElement, VectorVariableDeclarator,
};

pub unsafe fn id(t: *mut Tree, name: basic_string_view<i8, CharTraitsI8>) -> *mut Identifier {
    let id = Tree::make::<Identifier>(t, -1, -1);
    (*id).name = Tree::intern(t, name);
    id
}

pub unsafe fn num(t: *mut Tree, value: f64) -> *mut NumericLiteral {
    let n = Tree::make::<NumericLiteral>(t, -1, -1);
    (*n).value = value;
    n
}

pub unsafe fn str_(t: *mut Tree, value: basic_string_view<i8, CharTraitsI8>) -> *mut StringLiteral {
    let s = Tree::make_3::<StringLiteral>(t, -1, -1);
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t_2.p(), value, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::assign_move(&raw mut (*s).value, t_2.live());
    }
    s
}

pub unsafe fn bool_(t: *mut Tree, value: bool) -> *mut BooleanLiteral {
    let b = Tree::make::<BooleanLiteral>(t, -1, -1);
    (*b).value = value;
    b
}

pub unsafe fn null(t: *mut Tree) -> *mut NullLiteral { Tree::make::<NullLiteral>(t, -1, -1) }

pub unsafe fn undefined(t: *mut Tree) -> *mut Identifier {
    id(
        t,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"undefined".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    )
}

/// without 'n'
pub unsafe fn bigint(t: *mut Tree, digits: basic_string_view<i8, CharTraitsI8>) -> *mut BigIntLiteral {
    let b = Tree::make::<BigIntLiteral>(t, -1, -1);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        add_move_str(
            t_3.p(),
            {
                <basic_string<i8>>::construct_with_t(t_2.p(), digits, rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            c"n".as_ptr(),
        );
        (*b).raw = Tree::intern(t, <basic_string<i8>>::to_string_view(t_3.live()));
    }
    b
}

pub unsafe fn regexp(
    t: *mut Tree,
    pattern: basic_string_view<i8, CharTraitsI8>,
    flags: basic_string_view<i8, CharTraitsI8>,
) -> *mut RegExpLiteral {
    let r = Tree::make::<RegExpLiteral>(t, -1, -1);
    (*r).pattern = Tree::intern(t, pattern);
    (*r).regexp_flags = Tree::intern(t, flags);
    r
}

pub unsafe fn this_(t: *mut Tree) -> *mut ThisExpression { Tree::make::<ThisExpression>(t, -1, -1) }

pub unsafe fn new_target(t: *mut Tree) -> *mut MetaProperty {
    let m = Tree::make::<MetaProperty>(t, -1, -1);
    (*m).meta_kind = MetaPropertyKind::NewTarget;
    m
}

pub unsafe fn template(
    t: *mut Tree,
    strings: *mut VectorStringViewAllocator,
    expressions: *mut VectorExpressionPtrAllocator,
) -> *mut TemplateLiteral {
    let tl = Tree::make_2::<TemplateLiteral>(t, -1, -1);
    let mut i: usize = 0;
    while i < VectorStringViewAllocator::size(strings) {
        let e = Tree::make_3::<TemplateElement>(t, -1, -1);
        (*e).raw = Tree::intern(t, *VectorStringViewAllocator::index(strings, i));
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(
                t_2.p(),
                *VectorStringViewAllocator::index(strings, i),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::assign_move(&raw mut (*e).cooked, t_2.live());
        }
        (*e).tail = i + 1 == VectorStringViewAllocator::size(strings);
        VectorTemplateElement::push_back(&raw mut (*tl).quasis, e);
        i += 1;
    }
    VectorExpressionPtrAllocator::assign_move(&raw mut (*tl).expressions, expressions);
    tl
}

pub unsafe fn array(t: *mut Tree, elements: *mut VectorExpressionPtrAllocator) -> *mut ArrayExpression {
    let a = Tree::make_2::<ArrayExpression>(t, -1, -1);
    VectorExpressionPtrAllocator::assign_move(&raw mut (*a).elements, elements);
    a
}

pub unsafe fn object(t: *mut Tree, properties: *mut VectorNodePtrAllocator) -> *mut ObjectExpression {
    let o = Tree::make_2::<ObjectExpression>(t, -1, -1);
    VectorNodePtrAllocator::assign_move(&raw mut (*o).properties, properties);
    o
}

pub unsafe fn prop(t: *mut Tree, key: basic_string_view<i8, CharTraitsI8>, value: *mut Expression) -> *mut Property {
    let p = Tree::make::<Property>(t, -1, -1);
    (*p).key = id(t, key) as *mut Expression;
    (*p).value = value;
    p
}

pub unsafe fn prop_expression(
    t: *mut Tree,
    key: *mut Expression,
    value: *mut Expression,
    computed: bool,
) -> *mut Property {
    let p = Tree::make::<Property>(t, -1, -1);
    (*p).key = key;
    (*p).value = value;
    (*p).computed = computed;
    p
}

pub unsafe fn accessor(
    t: *mut Tree,
    key: basic_string_view<i8, CharTraitsI8>,
    fn_: *mut FunctionExpression,
    getter: bool,
) -> *mut Property {
    let p = prop(t, key, fn_ as *mut Expression);
    (*p).property_kind = if getter { PropertyKind::Get } else { PropertyKind::Set };
    p
}

pub unsafe fn method(
    t: *mut Tree,
    key: basic_string_view<i8, CharTraitsI8>,
    fn_: *mut FunctionExpression,
) -> *mut Property {
    let p = prop(t, key, fn_ as *mut Expression);
    (*p).method = true;
    p
}

pub unsafe fn spread(t: *mut Tree, argument: *mut Expression) -> *mut SpreadElement {
    let s = Tree::make::<SpreadElement>(t, -1, -1);
    (*s).argument = argument;
    s
}

/// `...argument`: a rest parameter, or the rest element of a pattern.
pub unsafe fn rest(t: *mut Tree, argument: *mut Expression) -> *mut RestElement {
    let r = Tree::make::<RestElement>(t, -1, -1);
    (*r).argument = argument;
    r
}

/// `left = right`: a parameter or a pattern element with a default value.
pub unsafe fn with_default(t: *mut Tree, left: *mut Expression, right: *mut Expression) -> *mut AssignmentPattern {
    let p = Tree::make::<AssignmentPattern>(t, -1, -1);
    (*p).left = left;
    (*p).right = right;
    p
}

pub unsafe fn unary(t: *mut Tree, op: UnaryOp, argument: *mut Expression) -> *mut UnaryExpression {
    let u = Tree::make::<UnaryExpression>(t, -1, -1);
    (*u).op = op;
    (*u).argument = argument;
    u
}

pub unsafe fn update(t: *mut Tree, op: UpdateOp, prefix: bool, argument: *mut Expression) -> *mut UpdateExpression {
    let u = Tree::make::<UpdateExpression>(t, -1, -1);
    (*u).op = op;
    (*u).prefix = prefix;
    (*u).argument = argument;
    u
}

pub unsafe fn binary(
    t: *mut Tree,
    op: BinaryOp,
    left: *mut Expression,
    right: *mut Expression,
) -> *mut BinaryExpression {
    let b = Tree::make::<BinaryExpression>(t, -1, -1);
    (*b).op = op;
    (*b).left = left;
    (*b).right = right;
    b
}

pub unsafe fn logical(
    t: *mut Tree,
    op: LogicalOp,
    left: *mut Expression,
    right: *mut Expression,
) -> *mut LogicalExpression {
    let l = Tree::make::<LogicalExpression>(t, -1, -1);
    (*l).op = op;
    (*l).left = left;
    (*l).right = right;
    l
}

pub unsafe fn assign(
    t: *mut Tree,
    target: *mut Expression,
    value: *mut Expression,
    op: AssignOp,
) -> *mut AssignmentExpression {
    let a = Tree::make::<AssignmentExpression>(t, -1, -1);
    (*a).op = op;
    (*a).left = target;
    (*a).right = value;
    a
}

pub unsafe fn cond(
    t: *mut Tree,
    test: *mut Expression,
    consequent: *mut Expression,
    alternate: *mut Expression,
) -> *mut ConditionalExpression {
    let c = Tree::make::<ConditionalExpression>(t, -1, -1);
    (*c).test = test;
    (*c).consequent = consequent;
    (*c).alternate = alternate;
    c
}

pub unsafe fn seq(t: *mut Tree, expressions: *mut VectorExpressionPtrAllocator) -> *mut SequenceExpression {
    let s = Tree::make_2::<SequenceExpression>(t, -1, -1);
    VectorExpressionPtrAllocator::assign_move(&raw mut (*s).expressions, expressions);
    s
}

pub unsafe fn member(
    t: *mut Tree,
    object: *mut Expression,
    name: basic_string_view<i8, CharTraitsI8>,
) -> *mut MemberExpression {
    let m = Tree::make::<MemberExpression>(t, -1, -1);
    (*m).object = object;
    (*m).property = id(t, name) as *mut Expression;
    m
}

pub unsafe fn index(t: *mut Tree, object: *mut Expression, index: *mut Expression) -> *mut MemberExpression {
    let m = Tree::make::<MemberExpression>(t, -1, -1);
    (*m).object = object;
    (*m).property = index;
    (*m).computed = true;
    m
}

pub unsafe fn call(
    t: *mut Tree,
    callee: *mut Expression,
    args: *mut VectorExpressionPtrAllocator,
) -> *mut CallExpression {
    let c = Tree::make_2::<CallExpression>(t, -1, -1);
    (*c).callee = callee;
    VectorExpressionPtrAllocator::assign_move(&raw mut (*c).arguments, args);
    c
}

pub unsafe fn call_method(
    t: *mut Tree,
    object: *mut Expression,
    name: basic_string_view<i8, CharTraitsI8>,
    args: *mut VectorExpressionPtrAllocator,
) -> *mut CallExpression {
    call(t, member(t, object, name) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0)
}

pub unsafe fn make(
    t: *mut Tree,
    callee: *mut Expression,
    args: *mut VectorExpressionPtrAllocator,
) -> *mut NewExpression {
    let n = Tree::make_2::<NewExpression>(t, -1, -1);
    (*n).callee = callee;
    VectorExpressionPtrAllocator::assign_move(&raw mut (*n).arguments, args);
    n
}

pub unsafe fn native(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    args: *mut VectorExpressionPtrAllocator,
) -> *mut NativeCallExpression {
    let n = Tree::make_2::<NativeCallExpression>(t, -1, -1);
    (*n).name = Tree::intern(t, name);
    VectorExpressionPtrAllocator::assign_move(&raw mut (*n).arguments, args);
    n
}

pub unsafe fn await_(t: *mut Tree, argument: *mut Expression) -> *mut AwaitExpression {
    let a = Tree::make::<AwaitExpression>(t, -1, -1);
    (*a).argument = argument;
    a
}

pub unsafe fn yield_(t: *mut Tree, argument: *mut Expression, delegate: bool) -> *mut YieldExpression {
    let y = Tree::make::<YieldExpression>(t, -1, -1);
    (*y).argument = argument;
    (*y).delegate = delegate;
    y
}

pub unsafe fn chain(t: *mut Tree, expression: *mut Expression) -> *mut ChainExpression {
    let c = Tree::make::<ChainExpression>(t, -1, -1);
    (*c).expression = expression;
    c
}

pub unsafe fn fill_function(
    t: *mut Tree,
    fn_: *mut FunctionData,
    name: basic_string_view<i8, CharTraitsI8>,
    params: *mut VectorStringViewAllocator,
    body: *mut VectorStatementPtrAllocator,
    is_async: bool,
    is_generator: bool,
) {
    if !name.empty() {
        (*fn_).name = id(t, name);
    }
    for param in rt::values(VectorStringViewAllocator::begin(params).__i, VectorStringViewAllocator::end(params).__i) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut (*fn_).params, id(t, param) as *mut Expression);
    }
    if !body.is_null() {
        (*fn_).body = block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0);
    }
    (*fn_).is_async = is_async;
    (*fn_).is_generator = is_generator;
}

/// Functions. `body` statements are moved into a fresh block.
pub unsafe fn function(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    params: *mut VectorStringViewAllocator,
    body: *mut VectorStatementPtrAllocator,
    is_async: bool,
    is_generator: bool,
) -> *mut FunctionExpression {
    let fn_ = Tree::make_2::<FunctionExpression>(t, -1, -1);
    fill_function(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
        name,
        params,
        body,
        is_async,
        is_generator,
    );
    fn_
}

pub unsafe fn arrow(
    t: *mut Tree,
    params: *mut VectorStringViewAllocator,
    body: *mut VectorStatementPtrAllocator,
    is_async: bool,
) -> *mut ArrowFunctionExpression {
    let fn_ = Tree::make_2::<ArrowFunctionExpression>(t, -1, -1);
    fill_function(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
        basic_string_view::<i8, CharTraitsI8>::new(),
        params,
        body,
        is_async,
        false,
    );
    (*fn_).base_function_data.is_arrow = true;
    fn_
}

pub unsafe fn arrow_expr(
    t: *mut Tree,
    params: *mut VectorStringViewAllocator,
    body: *mut Expression,
    is_async: bool,
) -> *mut ArrowFunctionExpression {
    let fn_ = Tree::make_2::<ArrowFunctionExpression>(t, -1, -1);
    fill_function(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
        basic_string_view::<i8, CharTraitsI8>::new(),
        params,
        std::ptr::null_mut::<VectorStatementPtrAllocator>(),
        is_async,
        false,
    );
    (*fn_).base_function_data.is_arrow = true;
    (*fn_).base_function_data.expression_body = body;
    fn_
}

pub unsafe fn function_decl(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    params: *mut VectorStringViewAllocator,
    body: *mut VectorStatementPtrAllocator,
    is_async: bool,
    is_generator: bool,
) -> *mut FunctionDeclaration {
    let fn_ = Tree::make_2::<FunctionDeclaration>(t, -1, -1);
    fill_function(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
        name,
        params,
        body,
        is_async,
        is_generator,
    );
    fn_
}

pub unsafe fn class_method(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    fn_: *mut FunctionExpression,
    kind: MethodKind,
    is_static: bool,
) -> *mut MethodDefinition {
    class_method_expression(t, id(t, name) as *mut Expression, fn_, kind, is_static)
}

pub unsafe fn class_field(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    value: *mut Expression,
    is_static: bool,
) -> *mut PropertyDefinition {
    class_field_expression(t, id(t, name) as *mut Expression, value, is_static)
}

/// The same with an explicit key node (a PrivateIdentifier for `#name`
/// members, or any expression for computed keys).
pub unsafe fn class_method_expression(
    t: *mut Tree,
    key: *mut Expression,
    fn_: *mut FunctionExpression,
    kind: MethodKind,
    is_static: bool,
) -> *mut MethodDefinition {
    let m = Tree::make::<MethodDefinition>(t, -1, -1);
    (*m).key = key;
    (*m).value = fn_;
    (*m).method_kind = kind;
    (*m).is_static = is_static;
    m
}

pub unsafe fn class_field_expression(
    t: *mut Tree,
    key: *mut Expression,
    value: *mut Expression,
    is_static: bool,
) -> *mut PropertyDefinition {
    let p = Tree::make::<PropertyDefinition>(t, -1, -1);
    (*p).key = key;
    (*p).value = value;
    (*p).is_static = is_static;
    p
}

/// name without the '#'
pub unsafe fn private_id(t: *mut Tree, name: basic_string_view<i8, CharTraitsI8>) -> *mut PrivateIdentifier {
    let p = Tree::make::<PrivateIdentifier>(t, -1, -1);
    (*p).name = Tree::intern(t, name);
    p
}

/// `object.#name` (name without the '#').
pub unsafe fn private_member(
    t: *mut Tree,
    object: *mut Expression,
    name: basic_string_view<i8, CharTraitsI8>,
) -> *mut MemberExpression {
    let m = Tree::make::<MemberExpression>(t, -1, -1);
    (*m).object = object;
    (*m).property = private_id(t, name) as *mut Expression;
    m
}

pub unsafe fn fill_class(
    t: *mut Tree,
    cls: *mut ClassData,
    name: basic_string_view<i8, CharTraitsI8>,
    super_class: *mut Expression,
    members: *mut VectorNodePtrAllocator,
) {
    if !name.empty() {
        (*cls).name = id(t, name);
    }
    (*cls).super_class = super_class;
    (*cls).body = Tree::make_2::<ClassBody>(t, -1, -1);
    VectorNodePtrAllocator::assign_move(&raw mut (*(*cls).body).members, members);
}

pub unsafe fn class_decl(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    super_class: *mut Expression,
    members: *mut VectorNodePtrAllocator,
) -> *mut ClassDeclaration {
    let cls = Tree::make::<ClassDeclaration>(t, -1, -1);
    fill_class(
        t,
        if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data },
        name,
        super_class,
        members,
    );
    cls
}

pub unsafe fn class(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    super_class: *mut Expression,
    members: *mut VectorNodePtrAllocator,
) -> *mut ClassExpression {
    let cls = Tree::make::<ClassExpression>(t, -1, -1);
    fill_class(
        t,
        if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data },
        name,
        super_class,
        members,
    );
    cls
}

/// Statements.
pub unsafe fn expr_stmt(t: *mut Tree, expression: *mut Expression) -> *mut ExpressionStatement {
    let s = Tree::make::<ExpressionStatement>(t, -1, -1);
    (*s).expression = expression;
    s
}

pub unsafe fn declare(
    t: *mut Tree,
    kind: VariableKind,
    name: basic_string_view<i8, CharTraitsI8>,
    init: *mut Expression,
) -> *mut VariableDeclaration {
    let d = Tree::make_2::<VariableDeclaration>(t, -1, -1);
    (*d).declaration_kind = kind;
    let declarator = Tree::make::<VariableDeclarator>(t, -1, -1);
    (*declarator).target = id(t, name) as *mut Expression;
    (*declarator).init = init;
    VectorVariableDeclarator::push_back(&raw mut (*d).declarations, declarator);
    d
}

pub unsafe fn let_(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    init: *mut Expression,
) -> *mut VariableDeclaration {
    declare(t, VariableKind::Let, name, init)
}

pub unsafe fn const_(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    init: *mut Expression,
) -> *mut VariableDeclaration {
    declare(t, VariableKind::Const, name, init)
}

pub unsafe fn var(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    init: *mut Expression,
) -> *mut VariableDeclaration {
    declare(t, VariableKind::Var, name, init)
}

pub unsafe fn block(t: *mut Tree, body: *mut VectorStatementPtrAllocator) -> *mut BlockStatement {
    let b = Tree::make_2::<BlockStatement>(t, -1, -1);
    VectorStatementPtrAllocator::assign_move(&raw mut (*b).body, body);
    b
}

/// Wraps a statement into a block unless it already is one.
pub unsafe fn as_block(t: *mut Tree, statement: *mut Statement) -> *mut BlockStatement {
    let block = Node::as_::<BlockStatement, { BlockStatement::KIND as u8 }>(statement as *mut Node);
    if !block.is_null() {
        return block;
    }
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [statement];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        self::block(t, t_3.live())
    }
}

pub unsafe fn if_(
    t: *mut Tree,
    test: *mut Expression,
    consequent: *mut Statement,
    alternate: *mut Statement,
) -> *mut IfStatement {
    let s = Tree::make::<IfStatement>(t, -1, -1);
    (*s).test = test;
    (*s).consequent = consequent;
    (*s).alternate = alternate;
    s
}

pub unsafe fn return_(t: *mut Tree, argument: *mut Expression) -> *mut ReturnStatement {
    let s = Tree::make::<ReturnStatement>(t, -1, -1);
    (*s).argument = argument;
    s
}

pub unsafe fn throw(t: *mut Tree, argument: *mut Expression) -> *mut ThrowStatement {
    let s = Tree::make::<ThrowStatement>(t, -1, -1);
    (*s).argument = argument;
    s
}

pub unsafe fn for_(
    t: *mut Tree,
    init: *mut Node,
    test: *mut Expression,
    update: *mut Expression,
    body: *mut Statement,
) -> *mut ForStatement {
    let s = Tree::make::<ForStatement>(t, -1, -1);
    (*s).init = init;
    (*s).test = test;
    (*s).update = update;
    (*s).body = body;
    s
}

/// for (let i = 0; i < count; i++) body
pub unsafe fn counted_loop(
    t: *mut Tree,
    counter: basic_string_view<i8, CharTraitsI8>,
    count: *mut Expression,
    body: *mut Statement,
) -> *mut ForStatement {
    for_(
        t,
        &raw mut (*let_(t, counter, num(t, 0.0) as *mut Expression)).base.base,
        binary(t, BinaryOp::LessThan, id(t, counter) as *mut Expression, count) as *mut Expression,
        update(t, UpdateOp::Increment, false, id(t, counter) as *mut Expression) as *mut Expression,
        body,
    )
}

pub unsafe fn while_(t: *mut Tree, test: *mut Expression, body: *mut Statement) -> *mut WhileStatement {
    let s = Tree::make::<WhileStatement>(t, -1, -1);
    (*s).test = test;
    (*s).body = body;
    s
}

pub unsafe fn do_while(t: *mut Tree, body: *mut Statement, test: *mut Expression) -> *mut DoWhileStatement {
    let s = Tree::make::<DoWhileStatement>(t, -1, -1);
    (*s).body = body;
    (*s).test = test;
    s
}

pub unsafe fn for_of(
    t: *mut Tree,
    kind: VariableKind,
    name: basic_string_view<i8, CharTraitsI8>,
    iterable: *mut Expression,
    body: *mut Statement,
    is_await: bool,
) -> *mut ForOfStatement {
    let s = Tree::make::<ForOfStatement>(t, -1, -1);
    (*s).left = &raw mut (*declare(t, kind, name, std::ptr::null_mut::<Expression>())).base.base;
    (*s).right = iterable;
    (*s).body = body;
    (*s).is_await = is_await;
    s
}

pub unsafe fn for_in(
    t: *mut Tree,
    kind: VariableKind,
    name: basic_string_view<i8, CharTraitsI8>,
    object: *mut Expression,
    body: *mut Statement,
) -> *mut ForInStatement {
    let s = Tree::make::<ForInStatement>(t, -1, -1);
    (*s).left = &raw mut (*declare(t, kind, name, std::ptr::null_mut::<Expression>())).base.base;
    (*s).right = object;
    (*s).body = body;
    s
}

pub unsafe fn try_(
    t: *mut Tree,
    block: *mut VectorStatementPtrAllocator,
    catch_param: basic_string_view<i8, CharTraitsI8>,
    handler: *mut VectorStatementPtrAllocator,
    finalizer: *mut VectorStatementPtrAllocator,
) -> *mut TryStatement {
    let s = Tree::make::<TryStatement>(t, -1, -1);
    (*s).block = self::block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(block)).0);
    let clause = Tree::make::<CatchClause>(t, -1, -1);
    if !catch_param.empty() {
        (*clause).param = id(t, catch_param) as *mut Expression;
    }
    (*clause).body = self::block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(handler)).0);
    (*s).handler = clause;
    if !finalizer.is_null() {
        (*s).finalizer = self::block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(finalizer)).0);
    }
    s
}

pub unsafe fn switch(
    t: *mut Tree,
    discriminant: *mut Expression,
    cases: *mut VectorSwitchCase,
) -> *mut SwitchStatement {
    let s = Tree::make_2::<SwitchStatement>(t, -1, -1);
    (*s).discriminant = discriminant;
    VectorSwitchCase::assign_move(&raw mut (*s).cases, cases);
    s
}

pub unsafe fn case(t: *mut Tree, test: *mut Expression, body: *mut VectorStatementPtrAllocator) -> *mut SwitchCase {
    let c = Tree::make_2::<SwitchCase>(t, -1, -1);
    (*c).test = test;
    VectorStatementPtrAllocator::assign_move(&raw mut (*c).consequent, body);
    c
}

pub unsafe fn break_(t: *mut Tree, label: basic_string_view<i8, CharTraitsI8>) -> *mut BreakStatement {
    let s = Tree::make::<BreakStatement>(t, -1, -1);
    if !label.empty() {
        (*s).label = id(t, label);
    }
    s
}

pub unsafe fn continue_(t: *mut Tree, label: basic_string_view<i8, CharTraitsI8>) -> *mut ContinueStatement {
    let s = Tree::make::<ContinueStatement>(t, -1, -1);
    if !label.empty() {
        (*s).label = id(t, label);
    }
    s
}

pub unsafe fn labeled(
    t: *mut Tree,
    label: basic_string_view<i8, CharTraitsI8>,
    body: *mut Statement,
) -> *mut LabeledStatement {
    let s = Tree::make::<LabeledStatement>(t, -1, -1);
    (*s).label = id(t, label);
    (*s).body = body;
    s
}

pub unsafe fn empty(t: *mut Tree) -> *mut EmptyStatement { Tree::make::<EmptyStatement>(t, -1, -1) }

/// Sets the source position of every node in `node`'s subtree to
/// [anchor, anchor] so that textual-order based analyses (TDZ
/// approximation) treat synthesized code as located at `anchor`.
pub unsafe fn anchor(node: *mut Node, anchor: i32) {
    walk::<AnchorClosure, AnchorClosure>(node, &mut AnchorClosure { anchor });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnchorClosure {
    pub anchor: i32,
}

impl AnchorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        (*n).start = (*this).anchor;
        (*n).end = (*this).anchor;
        true
    }
}

impl Call_2 for AnchorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { AnchorClosure::call(this, n) }
}
