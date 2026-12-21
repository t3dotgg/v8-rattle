// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cpp-builder.cc, src/torque/cpp-builder.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function, function_7};
use crate::lib::ios::streampos;
use crate::lib::iterator::back_inserter;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::stack::stack;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::torque::copies::lib::algorithm::transform_function_parameter;
use crate::src::torque::copies::lib::ios::ne;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, print_source_position};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{lib::string::eq};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateParameter {
    pub name: string,
    pub type_: string,
}

impl TemplateParameter {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { name: string::new_copy(other.name.p()), type_: string::new_copy(other.type_.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_.destroy();
        self.name.destroy();
    }
}

rt::forward!(TemplateParameter as NewWithZone<Ptr<TemplateParameter>, false, (), (), (), false>: new(other: Ptr<TemplateParameter>) -> Self = Self::new_copy);

impl TemplateParameter {
    #[inline]
    pub unsafe fn new(name: Ptr<string>) -> Self { Self { name: string::new_move(name), type_: string::new() } }
}

impl rt::Destroy for TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemplateParameter) { TemplateParameter::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Class {
    pub template_parameters: vector<TemplateParameter, allocator<TemplateParameter>>,
    pub name: string,
}

impl Class {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.name.destroy();
        self.template_parameters.destroy_4();
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>) -> Self {
        Self { template_parameters: vector::new(), name: string::new_move(name) }
    }

    #[inline]
    pub unsafe fn with_template_parameters(
        template_parameters: Ptr<vector<TemplateParameter, allocator<TemplateParameter>>>,
        name: Ptr<string>,
    ) -> Self {
        Self { template_parameters: vector::new_move(template_parameters), name: string::new_move(name) }
    }

    #[inline]
    pub unsafe fn get_name(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.name.p()); }

    #[inline]
    pub unsafe fn get_template_parameters(&self, ret: Ptr<vector<TemplateParameter, allocator<TemplateParameter>>>) {
        *ret.m() = vector::new_copy_3(self.template_parameters.p());
    }
}

impl rt::Destroy for Class {
    #[inline(always)]
    unsafe fn destroy(this: *mut Class) { Class::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub pos: SourcePosition,
    pub owning_class: Ptr<Class>,
    pub description: string,
    pub name: string,
    pub return_type: string,
    pub parameters: vector<FunctionParameter, allocator<FunctionParameter>>,
    pub flags: Flags<u32, u32, u32>,
    pub kythe_cb: function_7<*mut ostream, usize>,
}

pub type FunctionFlag = u32;
impl Function {
    pub const INLINE: FunctionFlag = 1;
    pub const V8_INLINE: FunctionFlag = 3;
    pub const CONST: FunctionFlag = 4;
    pub const CONSTEXPR: FunctionFlag = 8;
    pub const EXPORT: FunctionFlag = 0x10;
    pub const STATIC: FunctionFlag = 0x20;
    pub const OVERRIDE: FunctionFlag = 0x40;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionParameter {
    pub type_: string,
    pub name: string,
    pub default_value: string,
}

impl FunctionParameter {
    #[inline]
    pub unsafe fn new(type_: Ptr<string>, name: Ptr<string>, default_value: Ptr<string>) -> Self {
        Self {
            type_: string::new_move(type_),
            name: string::new_move(name),
            default_value: string::new_move(default_value),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: string::new_move(other.type_.p()),
            name: string::new_move(other.name.p()),
            default_value: string::new_move(other.default_value.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.default_value.destroy();
        self.name.destroy();
        self.type_.destroy();
    }
}

impl Function {
    #[inline]
    pub unsafe fn construct(&self, owning_class: Ptr<Class>, name: Ptr<string>) {
        self.m().pos = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        self.m().owning_class = owning_class;
        self.m().description = string::new();

        self.m().name = string::new_move(name);

        self.m().return_type = string::new();

        self.m().parameters = vector::<FunctionParameter, allocator<FunctionParameter>>::new();

        self.m().flags = Flags::<u32, u32, u32>::new();
        self.m().kythe_cb = <function_7<*mut ostream, usize>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.kythe_cb.destroy();
        self.parameters.destroy_4();
        self.return_type.destroy();
        self.name.destroy();
        self.description.destroy();
    }

    #[inline]
    pub unsafe fn default_getter(ret: Ptr<Self>, return_type: Ptr<string>, owner: Ptr<Class>, name: Ptr<string>) {
        ret.construct(owner, Ptr::to(&mut rt::scoped(string::new_move(name)).0));
        let _getter = rt::guard(ret);
        ret.set_return_type(Ptr::to(&mut rt::scoped(string::new_move(return_type)).0));
        ret.set_inline(true);
        ret.set_const(true);
        core::mem::forget(_getter);
    }

    #[inline]
    pub unsafe fn set_flag(&self, flag: FunctionFlag, value: bool) { self.flags.set(flag, value); }

    #[inline]
    pub unsafe fn has_flag(&self, flag: FunctionFlag) -> bool { bitand_4(self.flags, flag).eq_2(flag) }

    #[inline]
    pub unsafe fn is_const(&self) -> bool { self.has_flag(Self::CONST) }

    #[inline]
    pub unsafe fn is_constexpr(&self) -> bool { self.has_flag(Self::CONSTEXPR) }

    #[inline]
    pub unsafe fn is_export(&self) -> bool { self.has_flag(Self::EXPORT) }

    #[inline]
    pub unsafe fn is_inline(&self) -> bool { self.has_flag(Self::INLINE) }

    #[inline]
    pub unsafe fn is_static(&self) -> bool { self.has_flag(Self::STATIC) }

    #[inline]
    pub unsafe fn is_v8_inline(&self) -> bool { self.has_flag(Self::V8_INLINE) }

    #[inline]
    pub unsafe fn set_const(&self, v: bool) { self.set_flag(Self::CONST, v); }

    #[inline]
    pub unsafe fn set_inline(&self, v: bool) { self.set_flag(Self::INLINE, v); }

    #[inline]
    pub unsafe fn set_return_type(&self, return_type: Ptr<string>) { self.return_type.assign_move(return_type); }

    #[inline]
    pub unsafe fn add_parameter(&self, type_: Ptr<string>, name: Ptr<string>, default_value: Ptr<string>) {
        self.parameters.emplace_back_string_basic_string(type_, name, default_value);
    }

    #[inline]
    pub unsafe fn get_parameter_names(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        transform_function_parameter(
            self.parameters.begin(),
            self.parameters.end(),
            back_inserter(ret),
            GetParameterNamesClosure { _empty: 0 },
        );
        core::mem::forget(_names);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetParameterNamesClosure {
    pub _empty: u8,
}

impl GetParameterNamesClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, p: Ptr<FunctionParameter>) { *ret.m() = string::new_copy(p.name.p()); }
}

impl Function {
    pub const AUTOMATIC_INDENTATION: i32 = -1;

    #[inline]
    pub unsafe fn set_kythe_callback(&self, cb: Ptr<function_7<*mut ostream, usize>>) { self.kythe_cb.assign_move(cb); }
}

impl rt::Destroy for Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut Function) { Function::destroy(&*this) }
}

rt::forward!(FunctionParameter as NewWithZone<Ptr<FunctionParameter>, false, (), (), (), false>: new(other: Ptr<FunctionParameter>) -> Self = Self::new_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct File {
    pub stream: Ptr<ostream>,
    pub includes: SetStringString,
    pub namespaces: stack<string, deque<string>>,
}

impl File {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.namespaces.destroy_string();
        self.includes.destroy_4();
    }

    #[inline]
    pub unsafe fn construct(&self, stream: Ptr<ostream>) {
        self.m().stream = stream;
        self.includes.construct();

        self.m().namespaces = stack::<string, deque<string>>::new();
    }

    #[inline]
    pub unsafe fn shl<const N: usize>(&self, value: Ptr<[i8; N]>) -> Ptr<Self> {
        print_str(self.s(), value.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_str(&self, value: Ptr<i8>) -> Ptr<Self> {
        print_str(self.s(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_string(&self, value: Ptr<string>) -> Ptr<Self> {
        print_string(self.s(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn s(&self) -> Ptr<ostream> { self.stream }
}

impl rt::Destroy for File {
    #[inline(always)]
    unsafe fn destroy(this: *mut File) { File::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub file: Ptr<File>,
    pub name: string,
}

impl IncludeGuardScope {
    #[inline]
    pub unsafe fn construct(&self, file: Ptr<File>, name: Ptr<string>) {
        self.m().file = file;
        self.m().name = string::new_move(name);

        self.file.begin_include_guard(self.name.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.file.is_null() {
            self.file.end_include_guard(self.name.p());
        }
        self.name.destroy();
    }
}

impl Function {
    pub unsafe fn print_declaration_header(&self, stream: Ptr<ostream>, indentation: i32) {
        if !self.description.empty() {
            print_str(
                print_string(
                    print_str(
                        print_string(
                            stream,
                            Ptr::to(
                                &mut rt::scoped(string::with_n(
                                    indentation as usize,
                                    b' ' as i8,
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                        ),
                        c"// ".p(),
                    ),
                    self.description.p(),
                ),
                c"\n".p(),
            );
        }
        print_str(
            print_source_position(
                print_str(
                    print_string(
                        stream,
                        Ptr::to(
                            &mut rt::scoped(string::with_n(
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    ),
                    c"// ".p(),
                ),
                self.pos,
            ),
            c"\n".p(),
        );
        print_string(
            stream,
            Ptr::to(&mut rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0),
        );
        if self.is_export() {
            print_str(stream, c"V8_EXPORT_PRIVATE ".p());
        }
        if self.is_v8_inline() {
            print_str(stream, c"V8_INLINE ".p());
        } else if self.is_inline() {
            print_str(stream, c"inline ".p());
        }
        if self.is_static() {
            print_str(stream, c"static ".p());
        }
        if self.is_constexpr() {
            print_str(stream, c"constexpr ".p());
        }
        print_str(print_string(stream, self.return_type.p()), c" ".p());
        let begin: streampos = stream.tellp();
        print_string(stream, self.name.p());
        let end: streampos = stream.tellp();
        if self.kythe_cb.to_bool() && ne(end, streampos::new(-1)) {
            self.kythe_cb.call(stream, begin.to_i64() as usize, end.to_i64() as usize);
        }
        print_str(stream, c"(".p());
        let mut first = true;
        for p in rt::each(self.parameters.begin().__i, self.parameters.end().__i) {
            if !first {
                print_str(stream, c", ".p());
            }
            print_string(stream, p.type_.p());
            if !p.name.empty() {
                print_string(print_str(stream, c" ".p()), p.name.p());
            }
            if !p.default_value.empty() {
                print_string(print_str(stream, c" = ".p()), p.default_value.p());
            }
            first = false;
        }
        print_str(stream, c")".p());
        if self.is_const() {
            print_str(stream, c" const".p());
        }
    }

    pub unsafe fn print_declaration(&self, stream: Ptr<ostream>, mut indentation: i32) {
        if indentation == Self::AUTOMATIC_INDENTATION {
            indentation = if !self.owning_class.is_null() { 2 } else { 0 };
        }
        self.print_declaration_header(stream, indentation);
        print_str(stream, c";\n".p());
    }

    pub unsafe fn print_definition(
        &self,
        stream: Ptr<ostream>,
        builder: Ptr<function<*const __policy_storage, *mut ostream>>,
        indentation: i32,
    ) {
        self.print_begin_definition(stream, indentation);
        if builder.to_bool() {
            rt::ok!(builder.call_ostream(stream));
        }
        self.print_end_definition(stream, indentation);
    }

    pub unsafe fn print_inline_definition(
        &self,
        stream: Ptr<ostream>,
        builder: Ptr<function<*const __policy_storage, *mut ostream>>,
        indentation: i32,
    ) {
        self.print_declaration_header(stream, indentation);
        print_str(stream, c" {\n".p());
        if builder.to_bool() {
            builder.call_ostream(stream);
        }
        self.print_end_definition(stream, indentation);
    }

    pub unsafe fn print_begin_definition(&self, stream: Ptr<ostream>, indentation: i32) {
        print_str(
            print_source_position(
                print_str(
                    print_string(
                        stream,
                        Ptr::to(
                            &mut rt::scoped(string::with_n(
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    ),
                    c"// ".p(),
                ),
                self.pos,
            ),
            c"\n".p(),
        );
        rt::scoped!(string, scope = string::new());
        if !self.owning_class.is_null() {
            {
                rt::temp!(t, string);
                scope.assign_move({
                    self.owning_class.get_name(t.p());
                    t.live()
                });
            }
            let mut class_template_parameters = rt::room!(vector<TemplateParameter, allocator<TemplateParameter>>);
            self.owning_class.get_template_parameters(class_template_parameters.p());
            let _class_template_parameters = rt::guard(class_template_parameters.p());
            if !class_template_parameters.empty() {
                print_string(
                    stream,
                    Ptr::to(
                        &mut rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                    ),
                );
                print_str(stream, c"template<".p());
                scope.add_assign_i8(b'<' as i8);
                let mut first = true;
                for p in rt::each(class_template_parameters.begin().__i, class_template_parameters.end().__i) {
                    if !first {
                        print_str(stream, c", ".p());
                        scope.add_assign_2(c", ".p());
                    }
                    if p.type_.empty() {
                        print_string(print_str(stream, c"class ".p()), p.name.p());
                    } else {
                        print_string(print_str(print_string(stream, p.type_.p()), c" ".p()), p.name.p());
                    }
                    scope.add_assign(p.name.p());
                    first = false;
                }
                print_str(stream, c">\n".p());
                scope.add_assign_i8(b'>' as i8);
            }
            scope.add_assign_2(c"::".p());
        }
        print_string(
            print_str(
                print_string(
                    print_string(
                        stream,
                        Ptr::to(
                            &mut rt::scoped(string::with_n(
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    ),
                    self.return_type.p(),
                ),
                c" ".p(),
            ),
            scope.p(),
        );
        let begin: streampos = stream.tellp();
        print_string(stream, self.name.p());
        let end: streampos = stream.tellp();
        if self.kythe_cb.to_bool() && ne(end, streampos::new(-1)) {
            self.kythe_cb.call(stream, begin.to_i64() as usize, end.to_i64() as usize);
        }
        print_str(stream, c"(".p());
        let mut first = true;
        for p in rt::each(self.parameters.begin().__i, self.parameters.end().__i) {
            if !first {
                print_str(stream, c", ".p());
            }
            print_string(stream, p.type_.p());
            if !p.name.empty() {
                print_string(print_str(stream, c" ".p()), p.name.p());
            }
            first = false;
        }
        print_str(stream, c")".p());
        if self.is_const() {
            print_str(stream, c" const".p());
        }
        print_str(stream, c" {\n".p());
    }

    pub unsafe fn print_end_definition(&self, stream: Ptr<ostream>, indentation: i32) {
        print_string(
            stream,
            Ptr::to(&mut rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0),
        );
        print_str(stream, c"}\n\n".p());
    }
}

impl File {
    pub unsafe fn begin_include_guard(&self, name: Ptr<string>) {
        print_str(
            print_string(print_str(print_string(print_str(self.s(), c"#ifndef ".p()), name), c"\n#define ".p()), name),
            c"\n\n".p(),
        );
    }

    pub unsafe fn end_include_guard(&self, name: Ptr<string>) {
        print_str(print_string(print_str(self.s(), c"#endif // ".p()), name), c"\n".p());
    }

    pub unsafe fn begin_namespace(&self, name: Ptr<string>) {
        // DCHECK(!name.empty());
        // DCHECK_EQ(name.find(':'), std::string::npos);
        print_str(print_string(print_str(self.s(), c"namespace ".p()), name), c" {\n".p());
        self.namespaces.push(name);
    }

    pub unsafe fn begin_namespace_with_name1(&self, name0: Ptr<string>, name1: Ptr<string>) {
        self.begin_namespace(Ptr::to(&mut rt::scoped(string::new_copy(name0)).0));
        self.begin_namespace(Ptr::to(&mut rt::scoped(string::new_copy(name1)).0));
    }

    pub unsafe fn end_namespace(&self, name: Ptr<string>) {
        // DCHECK(!namespaces.empty());
        rt::dcheck!(eq(self.namespaces.top_mut_string(), name));
        print_str(
            print_string(print_str(self.s(), c"} // namespace ".p()), self.namespaces.top_mut_string()),
            c"\n".p(),
        );
        self.namespaces.pop_string();
    }

    pub unsafe fn end_namespace_with_name1(&self, name0: Ptr<string>, name1: Ptr<string>) {
        self.end_namespace(name1);
        self.end_namespace(name0);
    }
}
