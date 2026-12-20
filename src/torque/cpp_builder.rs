// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cpp-builder.cc, src/torque/cpp-builder.h

use crate::include::v8_maybe::{Destroy, NewWithZone};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateParameter {
    pub name: string,
    pub type_: string,
}

impl TemplateParameter {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { name: string::new_copy(&raw const (*other).name), type_: string::new_copy(&raw const (*other).type_) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).type_);
        string::destroy(&raw mut (*this).name);
    }
}

rt::forward!(TemplateParameter as NewWithZone<*const TemplateParameter, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(TemplateParameter as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl TemplateParameter {
    #[inline]
    pub unsafe fn new(name: *mut string) -> Self { Self { name: string::new_move(name), type_: string::new() } }
}

impl rt::Destroy for TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemplateParameter) { TemplateParameter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Class {
    pub template_parameters: vector<TemplateParameter, allocator<TemplateParameter>>,
    pub name: string,
}

impl Class {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).name);
        vector::<TemplateParameter, allocator<TemplateParameter>>::destroy_4(&raw mut (*this).template_parameters);
    }

    #[inline]
    pub unsafe fn new(name: *mut string) -> Self {
        Self {
            template_parameters: vector::<TemplateParameter, allocator<TemplateParameter>>::new(),
            name: string::new_move(name),
        }
    }

    #[inline]
    pub unsafe fn with_template_parameters(
        template_parameters: *mut vector<TemplateParameter, allocator<TemplateParameter>>,
        name: *mut string,
    ) -> Self {
        Self {
            template_parameters: vector::<TemplateParameter, allocator<TemplateParameter>>::new_move(
                template_parameters,
            ),
            name: string::new_move(name),
        }
    }

    #[inline]
    pub unsafe fn get_name(ret: *mut string, this: *const Self) { *ret = string::new_copy(&raw const (*this).name); }

    #[inline]
    pub unsafe fn get_template_parameters(
        ret: *mut vector<TemplateParameter, allocator<TemplateParameter>>,
        this: *const Self,
    ) {
        *ret = vector::<TemplateParameter, allocator<TemplateParameter>>::new_copy_3(
            &raw const (*this).template_parameters,
        );
    }
}

impl rt::Destroy for Class {
    #[inline(always)]
    unsafe fn destroy(this: *mut Class) { Class::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub pos: SourcePosition,
    pub owning_class: *mut Class,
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
    pub unsafe fn new(type_: *mut string, name: *mut string, default_value: *mut string) -> Self {
        Self {
            type_: string::new_move(type_),
            name: string::new_move(name),
            default_value: string::new_move(default_value),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            type_: string::new_move(&raw mut (*other).type_),
            name: string::new_move(&raw mut (*other).name),
            default_value: string::new_move(&raw mut (*other).default_value),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).default_value);
        string::destroy(&raw mut (*this).name);
        string::destroy(&raw mut (*this).type_);
    }
}

impl Function {
    #[inline]
    pub unsafe fn construct(this: *mut Self, owning_class: *mut Class, name: *mut string) {
        (*this).pos = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        (*this).owning_class = owning_class;
        (*this).description = string::new();

        (*this).name = string::new_move(name);

        (*this).return_type = string::new();

        (*this).parameters = vector::<FunctionParameter, allocator<FunctionParameter>>::new();

        (*this).flags = Flags::<u32, u32, u32>::new();
        (*this).kythe_cb = <function_7<*mut ostream, usize>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function_7<*mut ostream, usize>>::destroy(&raw mut (*this).kythe_cb);
        vector::<FunctionParameter, allocator<FunctionParameter>>::destroy_4(&raw mut (*this).parameters);
        string::destroy(&raw mut (*this).return_type);
        string::destroy(&raw mut (*this).name);
        string::destroy(&raw mut (*this).description);
    }

    #[inline]
    pub unsafe fn default_getter(ret: *mut Self, return_type: *mut string, owner: *mut Class, name: *mut string) {
        Self::construct(ret, owner, &mut rt::scoped(string::new_move(name)).0);
        let _getter = rt::guard(ret);
        Self::set_return_type(ret, &mut rt::scoped(string::new_move(return_type)).0);
        Self::set_inline(ret, true);
        Self::set_const(ret, true);
        core::mem::forget(_getter);
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, flag: FunctionFlag, value: bool) {
        Flags::<u32, u32, u32>::set(&raw mut (*this).flags, flag, value);
    }

    #[inline]
    pub unsafe fn has_flag(this: *const Self, flag: FunctionFlag) -> bool {
        bitand_4::<FunctionFlag, u32>((*this).flags, flag).eq_2(flag)
    }

    #[inline]
    pub unsafe fn is_const(this: *const Self) -> bool { Self::has_flag(this, Self::CONST) }

    #[inline]
    pub unsafe fn is_constexpr(this: *const Self) -> bool { Self::has_flag(this, Self::CONSTEXPR) }

    #[inline]
    pub unsafe fn is_export(this: *const Self) -> bool { Self::has_flag(this, Self::EXPORT) }

    #[inline]
    pub unsafe fn is_inline(this: *const Self) -> bool { Self::has_flag(this, Self::INLINE) }

    #[inline]
    pub unsafe fn is_static(this: *const Self) -> bool { Self::has_flag(this, Self::STATIC) }

    #[inline]
    pub unsafe fn is_v8_inline(this: *const Self) -> bool { Self::has_flag(this, Self::V8_INLINE) }

    #[inline]
    pub unsafe fn set_const(this: *mut Self, v: bool) { Self::set_flag(this, Self::CONST, v); }

    #[inline]
    pub unsafe fn set_inline(this: *mut Self, v: bool) { Self::set_flag(this, Self::INLINE, v); }

    #[inline]
    pub unsafe fn set_return_type(this: *mut Self, return_type: *mut string) {
        string::assign_move(&raw mut (*this).return_type, return_type);
    }

    #[inline]
    pub unsafe fn add_parameter(this: *mut Self, type_: *mut string, name: *mut string, default_value: *mut string) {
        vector::<FunctionParameter, allocator<FunctionParameter>>::emplace_back_string_basic_string(
            &raw mut (*this).parameters,
            type_,
            name,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn get_parameter_names(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::<string, allocator<string>>::new();
        let _names = rt::guard(ret);
        transform_function_parameter(
            vector::<FunctionParameter, allocator<FunctionParameter>>::begin(&raw const (*this).parameters),
            vector::<FunctionParameter, allocator<FunctionParameter>>::end(&raw const (*this).parameters),
            back_inserter::<vector<string, allocator<string>>>(ret),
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
    pub unsafe fn call(ret: *mut string, this: *const Self, p: *const FunctionParameter) {
        *ret = string::new_copy(&raw const (*p).name);
    }
}

impl Function {
    pub const AUTOMATIC_INDENTATION: i32 = -1;

    #[inline]
    pub unsafe fn set_kythe_callback(this: *mut Self, cb: *mut function_7<*mut ostream, usize>) {
        <function_7<*mut ostream, usize>>::assign_move(&raw mut (*this).kythe_cb, cb);
    }
}

impl rt::Destroy for Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut Function) { Function::destroy(this) }
}

rt::forward!(FunctionParameter as NewWithZone<*mut FunctionParameter, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(FunctionParameter as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct File {
    pub stream: *mut ostream,
    pub includes: SetStringString,
    pub namespaces: stack<string, deque<string>>,
}

impl File {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        stack::<string, deque<string>>::destroy_string(&raw mut (*this).namespaces);
        SetStringString::destroy_4(&raw mut (*this).includes);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, stream: *mut ostream) {
        (*this).stream = stream;
        SetStringString::construct(&raw mut (*this).includes);

        (*this).namespaces = stack::<string, deque<string>>::new();
    }

    #[inline]
    pub unsafe fn shl<const N: usize>(this: *mut Self, value: *const [i8; N]) -> *mut Self {
        print_str(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn shl_str(this: *mut Self, value: *const i8) -> *mut Self {
        print_str(Self::s(this), value);
        this
    }

    #[inline]
    pub unsafe fn shl_string(this: *mut Self, value: *const string) -> *mut Self {
        print_string(Self::s(this), value);
        this
    }

    #[inline]
    pub unsafe fn s(this: *mut Self) -> *mut ostream { (*this).stream }
}

impl rt::Destroy for File {
    #[inline(always)]
    unsafe fn destroy(this: *mut File) { File::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub file: *mut File,
    pub name: string,
}

impl IncludeGuardScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, file: *mut File, name: *mut string) {
        (*this).file = file;
        (*this).name = string::new_move(name);

        File::begin_include_guard((*this).file, &raw const (*this).name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).file.is_null() {
            File::end_include_guard((*this).file, &raw const (*this).name);
        }
        string::destroy(&raw mut (*this).name);
    }
}

rt::forward!(IncludeGuardScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Function {
    pub unsafe fn print_declaration_header(this: *const Self, stream: *mut ostream, indentation: i32) {
        if !string::empty(&raw const (*this).description) {
            print_str(
                print_string(
                    print_str(
                        print_string(
                            stream,
                            &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                        ),
                        c"// ".as_ptr(),
                    ),
                    &raw const (*this).description,
                ),
                c"\n".as_ptr(),
            );
        }
        print_str(
            print_source_position(
                print_str(
                    print_string(
                        stream,
                        &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                    ),
                    c"// ".as_ptr(),
                ),
                (*this).pos,
            ),
            c"\n".as_ptr(),
        );
        print_string(
            stream,
            &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
        );
        if Self::is_export(this) {
            print_str(stream, c"V8_EXPORT_PRIVATE ".as_ptr());
        }
        if Self::is_v8_inline(this) {
            print_str(stream, c"V8_INLINE ".as_ptr());
        } else if Self::is_inline(this) {
            print_str(stream, c"inline ".as_ptr());
        }
        if Self::is_static(this) {
            print_str(stream, c"static ".as_ptr());
        }
        if Self::is_constexpr(this) {
            print_str(stream, c"constexpr ".as_ptr());
        }
        print_str(print_string(stream, &raw const (*this).return_type), c" ".as_ptr());
        let begin: streampos = ostream::tellp(stream);
        print_string(stream, &raw const (*this).name);
        let end: streampos = ostream::tellp(stream);
        if <function_7<*mut ostream, usize>>::to_bool(&raw const (*this).kythe_cb) && ne(end, streampos::new(-1)) {
            <function_7<*mut ostream, usize>>::call(
                &raw const (*this).kythe_cb,
                stream,
                begin.to_i64() as usize,
                end.to_i64() as usize,
            );
        }
        print_str(stream, c"(".as_ptr());
        let mut first = true;
        for p in rt::each(
            vector::<FunctionParameter, allocator<FunctionParameter>>::begin(&raw const (*this).parameters).__i,
            vector::<FunctionParameter, allocator<FunctionParameter>>::end(&raw const (*this).parameters).__i,
        ) {
            if !first {
                print_str(stream, c", ".as_ptr());
            }
            print_string(stream, &raw const (*p).type_);
            if !string::empty(&raw const (*p).name) {
                print_string(print_str(stream, c" ".as_ptr()), &raw const (*p).name);
            }
            if !string::empty(&raw const (*p).default_value) {
                print_string(print_str(stream, c" = ".as_ptr()), &raw const (*p).default_value);
            }
            first = false;
        }
        print_str(stream, c")".as_ptr());
        if Self::is_const(this) {
            print_str(stream, c" const".as_ptr());
        }
    }

    pub unsafe fn print_declaration(this: *const Self, stream: *mut ostream, mut indentation: i32) {
        if indentation == Self::AUTOMATIC_INDENTATION {
            indentation = if !(*this).owning_class.is_null() { 2 } else { 0 };
        }
        Self::print_declaration_header(this, stream, indentation);
        print_str(stream, c";\n".as_ptr());
    }

    pub unsafe fn print_definition(
        this: *const Self,
        stream: *mut ostream,
        builder: *const function<*const __policy_storage, *mut ostream>,
        indentation: i32,
    ) {
        Self::print_begin_definition(this, stream, indentation);
        if function::<*const __policy_storage, *mut ostream>::to_bool(builder) {
            rt::ok!(function::<*const __policy_storage, *mut ostream>::call_ostream(builder, stream));
        }
        Self::print_end_definition(this, stream, indentation);
    }

    pub unsafe fn print_inline_definition(
        this: *const Self,
        stream: *mut ostream,
        builder: *const function<*const __policy_storage, *mut ostream>,
        indentation: i32,
    ) {
        Self::print_declaration_header(this, stream, indentation);
        print_str(stream, c" {\n".as_ptr());
        if function::<*const __policy_storage, *mut ostream>::to_bool(builder) {
            function::<*const __policy_storage, *mut ostream>::call_ostream(builder, stream);
        }
        Self::print_end_definition(this, stream, indentation);
    }

    pub unsafe fn print_begin_definition(this: *const Self, stream: *mut ostream, indentation: i32) {
        print_str(
            print_source_position(
                print_str(
                    print_string(
                        stream,
                        &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                    ),
                    c"// ".as_ptr(),
                ),
                (*this).pos,
            ),
            c"\n".as_ptr(),
        );
        rt::scoped!(string, scope = string::new());
        if !(*this).owning_class.is_null() {
            {
                rt::temp!(t, string);
                string::assign_move(&raw mut scope, {
                    Class::get_name(t.p(), (*this).owning_class);
                    t.live()
                });
            }
            let mut class_template_parameters = rt::room!(vector<TemplateParameter, allocator<TemplateParameter>>);
            Class::get_template_parameters(&raw mut class_template_parameters, (*this).owning_class);
            let _class_template_parameters = rt::guard(&raw mut class_template_parameters);
            if !vector::<TemplateParameter, allocator<TemplateParameter>>::empty(&raw const class_template_parameters) {
                print_string(
                    stream,
                    &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                );
                print_str(stream, c"template<".as_ptr());
                string::add_assign_i8(&raw mut scope, b'<' as i8);
                let mut first = true;
                for p in rt::each(
                    vector::<TemplateParameter, allocator<TemplateParameter>>::begin(
                        &raw const class_template_parameters,
                    )
                    .__i,
                    vector::<TemplateParameter, allocator<TemplateParameter>>::end(
                        &raw const class_template_parameters,
                    )
                    .__i,
                ) {
                    if !first {
                        print_str(stream, c", ".as_ptr());
                        string::add_assign_2(&raw mut scope, c", ".as_ptr());
                    }
                    if string::empty(&raw const (*p).type_) {
                        print_string(print_str(stream, c"class ".as_ptr()), &raw const (*p).name);
                    } else {
                        print_string(
                            print_str(print_string(stream, &raw const (*p).type_), c" ".as_ptr()),
                            &raw const (*p).name,
                        );
                    }
                    string::add_assign(&raw mut scope, &raw const (*p).name);
                    first = false;
                }
                print_str(stream, c">\n".as_ptr());
                string::add_assign_i8(&raw mut scope, b'>' as i8);
            }
            string::add_assign_2(&raw mut scope, c"::".as_ptr());
        }
        print_string(
            print_str(
                print_string(
                    print_string(
                        stream,
                        &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
                    ),
                    &raw const (*this).return_type,
                ),
                c" ".as_ptr(),
            ),
            &raw const scope,
        );
        let begin: streampos = ostream::tellp(stream);
        print_string(stream, &raw const (*this).name);
        let end: streampos = ostream::tellp(stream);
        if <function_7<*mut ostream, usize>>::to_bool(&raw const (*this).kythe_cb) && ne(end, streampos::new(-1)) {
            <function_7<*mut ostream, usize>>::call(
                &raw const (*this).kythe_cb,
                stream,
                begin.to_i64() as usize,
                end.to_i64() as usize,
            );
        }
        print_str(stream, c"(".as_ptr());
        let mut first = true;
        for p in rt::each(
            vector::<FunctionParameter, allocator<FunctionParameter>>::begin(&raw const (*this).parameters).__i,
            vector::<FunctionParameter, allocator<FunctionParameter>>::end(&raw const (*this).parameters).__i,
        ) {
            if !first {
                print_str(stream, c", ".as_ptr());
            }
            print_string(stream, &raw const (*p).type_);
            if !string::empty(&raw const (*p).name) {
                print_string(print_str(stream, c" ".as_ptr()), &raw const (*p).name);
            }
            first = false;
        }
        print_str(stream, c")".as_ptr());
        if Self::is_const(this) {
            print_str(stream, c" const".as_ptr());
        }
        print_str(stream, c" {\n".as_ptr());
    }

    pub unsafe fn print_end_definition(this: *const Self, stream: *mut ostream, indentation: i32) {
        print_string(
            stream,
            &rt::scoped(string::with_n(indentation as usize, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
        );
        print_str(stream, c"}\n\n".as_ptr());
    }
}

impl File {
    pub unsafe fn begin_include_guard(this: *mut Self, name: *const string) {
        print_str(
            print_string(
                print_str(print_string(print_str(Self::s(this), c"#ifndef ".as_ptr()), name), c"\n#define ".as_ptr()),
                name,
            ),
            c"\n\n".as_ptr(),
        );
    }

    pub unsafe fn end_include_guard(this: *mut Self, name: *const string) {
        print_str(print_string(print_str(Self::s(this), c"#endif // ".as_ptr()), name), c"\n".as_ptr());
    }

    pub unsafe fn begin_namespace(this: *mut Self, name: *mut string) {
        print_str(print_string(print_str(Self::s(this), c"namespace ".as_ptr()), name), c" {\n".as_ptr());
        stack::<string, deque<string>>::push_string(&raw mut (*this).namespaces, name);
    }

    pub unsafe fn begin_namespace_with_name1(this: *mut Self, name0: *mut string, name1: *mut string) {
        Self::begin_namespace(this, &mut rt::scoped(string::new_copy(name0)).0);
        Self::begin_namespace(this, &mut rt::scoped(string::new_copy(name1)).0);
    }

    pub unsafe fn end_namespace(this: *mut Self, name: *const string) {
        print_str(
            print_string(
                print_str(Self::s(this), c"} // namespace ".as_ptr()),
                stack::<string, deque<string>>::top_mut_string(&raw mut (*this).namespaces),
            ),
            c"\n".as_ptr(),
        );
        stack::<string, deque<string>>::pop_string(&raw mut (*this).namespaces);
    }

    pub unsafe fn end_namespace_with_name1(this: *mut Self, name0: *const string, name1: *const string) {
        Self::end_namespace(this, name1);
        Self::end_namespace(this, name0);
    }
}
