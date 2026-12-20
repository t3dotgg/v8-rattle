// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cpp-builder.cc, src/torque/cpp-builder.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional::{__policy_storage, function, function_7};
use crate::lib::ios::fpos;
use crate::lib::iterator::back_inserter;
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::stack::StackString_2;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorFunctionParameter, VectorStringAllocator, VectorTemplateParameter};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::{FlagsFooEnum, bitand_4};
use crate::src::torque::copies::lib::algorithm::transform_function_parameter;
use crate::src::torque::copies::lib::ios::ne;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, print_source_position};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateParameter {
    pub name: basic_string<i8>,
    pub type_: basic_string<i8>,
}

impl TemplateParameter {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, &raw const (*p1).name);

        <basic_string<i8>>::construct_copy(&raw mut (*this).type_, &raw const (*p1).type_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).type_);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*const TemplateParameter, 0, (), (), (), (), (), (), (), (), (), (), 0> for TemplateParameter {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TemplateParameter::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TemplateParameter::destroy(this) }
}

impl TemplateParameter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        <basic_string<i8>>::construct(&raw mut (*this).type_);
    }
}

impl rt::Destroy for TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemplateParameter) { TemplateParameter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Class {
    pub template_parameters: VectorTemplateParameter,
    pub name: basic_string<i8>,
}

impl Class {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        VectorTemplateParameter::destroy_8(&raw mut (*this).template_parameters);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>) {
        (*this).template_parameters = VectorTemplateParameter::new();

        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);
    }

    #[inline]
    pub unsafe fn construct_with_template_parameters(
        this: *mut Self,
        template_parameters: *mut VectorTemplateParameter,
        name: *mut basic_string<i8>,
    ) {
        (*this).template_parameters = VectorTemplateParameter::new_move(template_parameters);

        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);
    }

    #[inline]
    pub unsafe fn get_name(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).name);
    }

    #[inline]
    pub unsafe fn get_template_parameters(ret: *mut VectorTemplateParameter, this: *const Self) {
        VectorTemplateParameter::construct_copy_3(ret, &raw const (*this).template_parameters);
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
    pub description: basic_string<i8>,
    pub name: basic_string<i8>,
    pub return_type: basic_string<i8>,
    pub parameters: VectorFunctionParameter,
    pub flags: FlagsFooEnum,
    pub kythe_cb: function_7<*mut basic_ostream, usize>,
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
    pub type_: basic_string<i8>,
    pub name: basic_string<i8>,
    pub default_value: basic_string<i8>,
}

impl FunctionParameter {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_: *mut basic_string<i8>,
        name: *mut basic_string<i8>,
        default_value: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).type_, type_);

        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        <basic_string<i8>>::construct_move(&raw mut (*this).default_value, default_value);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::construct_move(&raw mut (*this).default_value, &raw mut (*p1).default_value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).default_value);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        <basic_string<i8>>::destroy(&raw mut (*this).type_);
    }
}

impl Function {
    #[inline]
    pub unsafe fn construct(this: *mut Self, owning_class: *mut Class, name: *mut basic_string<i8>) {
        (*this).pos = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        (*this).owning_class = owning_class;
        <basic_string<i8>>::construct(&raw mut (*this).description);

        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        <basic_string<i8>>::construct(&raw mut (*this).return_type);

        (*this).parameters = VectorFunctionParameter::new();

        (*this).flags = FlagsFooEnum::new();
        (*this).kythe_cb = <function_7<*mut basic_ostream, usize>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function_7<*mut basic_ostream, usize>>::destroy(&raw mut (*this).kythe_cb);
        VectorFunctionParameter::destroy_8(&raw mut (*this).parameters);
        <basic_string<i8>>::destroy(&raw mut (*this).return_type);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        <basic_string<i8>>::destroy(&raw mut (*this).description);
    }

    #[inline]
    pub unsafe fn default_getter(
        ret: *mut Self,
        return_type: *mut basic_string<i8>,
        owner: *mut Class,
        name: *mut basic_string<i8>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Self::construct(ret, owner, {
                <basic_string<i8>>::construct_move(t.p(), name);
                t.live()
            });
        }
        let _getter = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            Self::set_return_type(ret, {
                <basic_string<i8>>::construct_move(t.p(), return_type);
                t.live()
            });
        }
        Self::set_inline(ret, true);
        Self::set_const(ret, true);
        core::mem::forget(_getter);
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, flag: FunctionFlag, value: bool) {
        FlagsFooEnum::set(&raw mut (*this).flags, flag, value);
    }

    #[inline]
    pub unsafe fn has_flag(this: *const Self, flag: FunctionFlag) -> bool {
        bitand_4::<FunctionFlag, u32>((*this).flags, flag).eq_3(flag)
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
    pub unsafe fn set_return_type(this: *mut Self, return_type: *mut basic_string<i8>) {
        <basic_string<i8>>::assign_move(&raw mut (*this).return_type, return_type);
    }

    #[inline]
    pub unsafe fn add_parameter(
        this: *mut Self,
        type_: *mut basic_string<i8>,
        name: *mut basic_string<i8>,
        default_value: *mut basic_string<i8>,
    ) {
        VectorFunctionParameter::emplace_back_string_basic_string(
            &raw mut (*this).parameters,
            type_,
            name,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn get_parameter_names(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _names = rt::guard(ret);
        transform_function_parameter(
            VectorFunctionParameter::begin_const(&raw const (*this).parameters),
            VectorFunctionParameter::end_const(&raw const (*this).parameters),
            back_inserter::<VectorStringAllocator>(ret),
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
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, p: *const FunctionParameter) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*p).name);
    }
}

impl Function {
    pub const AUTOMATIC_INDENTATION: i32 = -1;

    #[inline]
    pub unsafe fn set_kythe_callback(this: *mut Self, cb: *mut function_7<*mut basic_ostream, usize>) {
        <function_7<*mut basic_ostream, usize>>::assign_move(&raw mut (*this).kythe_cb, cb);
    }
}

impl rt::Destroy for Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut Function) { Function::destroy(this) }
}

impl ConstructCopy<*mut FunctionParameter, 0, (), (), (), (), (), (), (), (), (), (), 0> for FunctionParameter {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { FunctionParameter::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for FunctionParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FunctionParameter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct File {
    pub stream: *mut basic_ostream,
    pub includes: SetStringString,
    pub namespaces: StackString_2,
}

impl File {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        StackString_2::destroy_string(&raw mut (*this).namespaces);
        SetStringString::destroy_6(&raw mut (*this).includes);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, stream: *mut basic_ostream) {
        (*this).stream = stream;
        SetStringString::construct(&raw mut (*this).includes);

        (*this).namespaces = StackString_2::new();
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
    pub unsafe fn shl_string(this: *mut Self, value: *const basic_string<i8>) -> *mut Self {
        print_string(Self::s(this), value);
        this
    }

    #[inline]
    pub unsafe fn s(this: *mut Self) -> *mut basic_ostream { (*this).stream }
}

impl rt::Destroy for File {
    #[inline(always)]
    unsafe fn destroy(this: *mut File) { File::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub file: *mut File,
    pub name: basic_string<i8>,
}

impl IncludeGuardScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, file: *mut File, name: *mut basic_string<i8>) {
        (*this).file = file;
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        File::begin_include_guard((*this).file, &raw const (*this).name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).file.is_null() {
            File::end_include_guard((*this).file, &raw const (*this).name);
        }
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IncludeGuardScope::destroy(this) }
}

impl Function {
    pub unsafe fn print_declaration_header(this: *const Self, stream: *mut basic_ostream, indentation: i32) {
        if !<basic_string<i8>>::empty(&raw const (*this).description) {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(stream, {
                                <basic_string<i8>>::construct_with_n(
                                    t.p(),
                                    indentation as usize,
                                    b' ' as i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            }),
                            c"// ".as_ptr(),
                        ),
                        &raw const (*this).description,
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_source_position(
                    print_str(
                        print_string(stream, {
                            <basic_string<i8>>::construct_with_n(
                                t.p(),
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        }),
                        c"// ".as_ptr(),
                    ),
                    (*this).pos,
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(stream, {
                <basic_string<i8>>::construct_with_n(
                    t.p(),
                    indentation as usize,
                    b' ' as i8,
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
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
        let begin: fpos = basic_ostream::tellp(stream);
        print_string(stream, &raw const (*this).name);
        let end: fpos = basic_ostream::tellp(stream);
        if <function_7<*mut basic_ostream, usize>>::to_bool(&raw const (*this).kythe_cb) && ne(end, fpos::new(-1)) {
            <function_7<*mut basic_ostream, usize>>::call(
                &raw const (*this).kythe_cb,
                stream,
                begin.to_i64() as usize,
                end.to_i64() as usize,
            );
        }
        print_str(stream, c"(".as_ptr());
        let mut first = true;
        for p in rt::each(
            VectorFunctionParameter::begin_const(&raw const (*this).parameters).__i,
            VectorFunctionParameter::end_const(&raw const (*this).parameters).__i,
        ) {
            if !first {
                print_str(stream, c", ".as_ptr());
            }
            print_string(stream, &raw const (*p).type_);
            if !<basic_string<i8>>::empty(&raw const (*p).name) {
                print_string(print_str(stream, c" ".as_ptr()), &raw const (*p).name);
            }
            if !<basic_string<i8>>::empty(&raw const (*p).default_value) {
                print_string(print_str(stream, c" = ".as_ptr()), &raw const (*p).default_value);
            }
            first = false;
        }
        print_str(stream, c")".as_ptr());
        if Self::is_const(this) {
            print_str(stream, c" const".as_ptr());
        }
    }

    pub unsafe fn print_declaration(this: *const Self, stream: *mut basic_ostream, mut indentation: i32) {
        if indentation == Self::AUTOMATIC_INDENTATION {
            indentation = if !(*this).owning_class.is_null() { 2 } else { 0 };
        }
        Self::print_declaration_header(this, stream, indentation);
        print_str(stream, c";\n".as_ptr());
    }

    pub unsafe fn print_definition(
        this: *const Self,
        stream: *mut basic_ostream,
        builder: *const function<*const __policy_storage, *mut basic_ostream>,
        indentation: i32,
    ) {
        Self::print_begin_definition(this, stream, indentation);
        if function::<*const __policy_storage, *mut basic_ostream>::to_bool(builder) {
            rt::ok!(function::<*const __policy_storage, *mut basic_ostream>::call_ostream(builder, stream));
        }
        Self::print_end_definition(this, stream, indentation);
    }

    pub unsafe fn print_inline_definition(
        this: *const Self,
        stream: *mut basic_ostream,
        builder: *const function<*const __policy_storage, *mut basic_ostream>,
        indentation: i32,
    ) {
        Self::print_declaration_header(this, stream, indentation);
        print_str(stream, c" {\n".as_ptr());
        if function::<*const __policy_storage, *mut basic_ostream>::to_bool(builder) {
            function::<*const __policy_storage, *mut basic_ostream>::call_ostream(builder, stream);
        }
        Self::print_end_definition(this, stream, indentation);
    }

    pub unsafe fn print_begin_definition(this: *const Self, stream: *mut basic_ostream, indentation: i32) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_source_position(
                    print_str(
                        print_string(stream, {
                            <basic_string<i8>>::construct_with_n(
                                t.p(),
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        }),
                        c"// ".as_ptr(),
                    ),
                    (*this).pos,
                ),
                c"\n".as_ptr(),
            );
        }
        rt::local!(scope, basic_string<i8>);
        <basic_string<i8>>::construct(scope);
        let _scope = rt::guard(scope);
        if !(*this).owning_class.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::assign_move(scope, {
                    Class::get_name(t.p(), (*this).owning_class);
                    t.live()
                });
            }
            let mut class_template_parameters = rt::room!(VectorTemplateParameter);
            Class::get_template_parameters(&raw mut class_template_parameters, (*this).owning_class);
            let _class_template_parameters = rt::guard(&raw mut class_template_parameters);
            if !VectorTemplateParameter::empty(&raw const class_template_parameters) {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string(stream, {
                        <basic_string<i8>>::construct_with_n(
                            t.p(),
                            indentation as usize,
                            b' ' as i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                print_str(stream, c"template<".as_ptr());
                <basic_string<i8>>::add_assign_i8(scope, b'<' as i8);
                let mut first = true;
                for p in rt::each(
                    VectorTemplateParameter::begin_const(&raw const class_template_parameters).__i,
                    VectorTemplateParameter::end_const(&raw const class_template_parameters).__i,
                ) {
                    if !first {
                        print_str(stream, c", ".as_ptr());
                        <basic_string<i8>>::add_assign_2(scope, c", ".as_ptr());
                    }
                    if <basic_string<i8>>::empty(&raw const (*p).type_) {
                        print_string(print_str(stream, c"class ".as_ptr()), &raw const (*p).name);
                    } else {
                        print_string(
                            print_str(print_string(stream, &raw const (*p).type_), c" ".as_ptr()),
                            &raw const (*p).name,
                        );
                    }
                    <basic_string<i8>>::add_assign(scope, &raw const (*p).name);
                    first = false;
                }
                print_str(stream, c">\n".as_ptr());
                <basic_string<i8>>::add_assign_i8(scope, b'>' as i8);
            }
            <basic_string<i8>>::add_assign_2(scope, c"::".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    print_string(
                        print_string(stream, {
                            <basic_string<i8>>::construct_with_n(
                                t.p(),
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        }),
                        &raw const (*this).return_type,
                    ),
                    c" ".as_ptr(),
                ),
                scope,
            );
        }
        let begin: fpos = basic_ostream::tellp(stream);
        print_string(stream, &raw const (*this).name);
        let end: fpos = basic_ostream::tellp(stream);
        if <function_7<*mut basic_ostream, usize>>::to_bool(&raw const (*this).kythe_cb) && ne(end, fpos::new(-1)) {
            <function_7<*mut basic_ostream, usize>>::call(
                &raw const (*this).kythe_cb,
                stream,
                begin.to_i64() as usize,
                end.to_i64() as usize,
            );
        }
        print_str(stream, c"(".as_ptr());
        let mut first = true;
        for p in rt::each(
            VectorFunctionParameter::begin_const(&raw const (*this).parameters).__i,
            VectorFunctionParameter::end_const(&raw const (*this).parameters).__i,
        ) {
            if !first {
                print_str(stream, c", ".as_ptr());
            }
            print_string(stream, &raw const (*p).type_);
            if !<basic_string<i8>>::empty(&raw const (*p).name) {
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

    pub unsafe fn print_end_definition(this: *const Self, stream: *mut basic_ostream, indentation: i32) {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(stream, {
                <basic_string<i8>>::construct_with_n(
                    t.p(),
                    indentation as usize,
                    b' ' as i8,
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        print_str(stream, c"}\n\n".as_ptr());
    }
}

impl File {
    pub unsafe fn begin_include_guard(this: *mut Self, name: *const basic_string<i8>) {
        print_str(
            print_string(
                print_str(print_string(print_str(Self::s(this), c"#ifndef ".as_ptr()), name), c"\n#define ".as_ptr()),
                name,
            ),
            c"\n\n".as_ptr(),
        );
    }

    pub unsafe fn end_include_guard(this: *mut Self, name: *const basic_string<i8>) {
        print_str(print_string(print_str(Self::s(this), c"#endif // ".as_ptr()), name), c"\n".as_ptr());
    }

    pub unsafe fn begin_namespace(this: *mut Self, name: *mut basic_string<i8>) {
        print_str(print_string(print_str(Self::s(this), c"namespace ".as_ptr()), name), c" {\n".as_ptr());
        StackString_2::push_move_string(&raw mut (*this).namespaces, name);
    }

    pub unsafe fn begin_namespace_with_name1(
        this: *mut Self,
        name0: *mut basic_string<i8>,
        name1: *mut basic_string<i8>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Self::begin_namespace(this, {
                <basic_string<i8>>::construct_copy(t.p(), name0);
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::begin_namespace(this, {
                <basic_string<i8>>::construct_copy(t.p(), name1);
                t.live()
            });
        }
    }

    pub unsafe fn end_namespace(this: *mut Self, name: *const basic_string<i8>) {
        print_str(
            print_string(
                print_str(Self::s(this), c"} // namespace ".as_ptr()),
                StackString_2::top_string(&raw mut (*this).namespaces),
            ),
            c"\n".as_ptr(),
        );
        StackString_2::pop_string(&raw mut (*this).namespaces);
    }

    pub unsafe fn end_namespace_with_name1(
        this: *mut Self,
        name0: *const basic_string<i8>,
        name1: *const basic_string<i8>,
    ) {
        Self::end_namespace(this, name1);
        Self::end_namespace(this, name0);
    }
}
