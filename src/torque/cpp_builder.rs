// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cpp-builder.cc, src/torque/cpp-builder.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_c4f7d, __policy_storage};
use crate::lib::__ios::fpos::streampos;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_Parameter, vector_TemplateParameter, vector_string};
use crate::lib::set::set_string;
use crate::lib::stack::stack_string;
use crate::lib::string::basic_string;
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::torque::copies::lib::__algorithm::transform::transform_9bee;
use crate::src::torque::copies::lib::__ios::fpos::op_ne___mbstate_t;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, op_shl};

impl Function {
    pub unsafe fn PrintDeclarationHeader(this: *const Self, stream: *mut ostream, indentation: i32) {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).description_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(stream, {
                                <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                                    t_1.p(),
                                    indentation as usize,
                                    b' ' as i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_1.live()
                            }),
                            c"// ".as_ptr(),
                        ),
                        &raw const (*this).description_,
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(stream, {
                            <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                                t_2.p(),
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        }),
                        c"// ".as_ptr(),
                    ),
                    (*this).pos_,
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(stream, {
                <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                    t_3.p(),
                    indentation as usize,
                    b' ' as i8,
                    rt::zeroed!(allocator<i8>),
                );
                t_3.live()
            });
        }
        if Self::IsExport(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c"V8_EXPORT_PRIVATE ".as_ptr());
        }
        if Self::IsV8Inline(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c"V8_INLINE ".as_ptr());
        } else if Self::IsInline(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c"inline ".as_ptr());
        }
        if Self::IsStatic(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c"static ".as_ptr());
        }
        if Self::IsConstexpr(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c"constexpr ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*this).return_type_),
            c" ".as_ptr(),
        );
        let begin: streampos = ostream::tellp(stream);
        op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*this).name_);
        let end: streampos = ostream::tellp(stream);
        if <__Cr_function_c4f7d<*mut ostream, usize>>::to_bool(&raw const (*this).kythe_cb_)
            && op_ne___mbstate_t(end, streampos::new(-1))
        {
            <__Cr_function_c4f7d<*mut ostream, usize>>::__Cr_call_T_T_T_const_53249(
                &raw const (*this).kythe_cb_,
                stream,
                begin.to_i64() as usize,
                end.to_i64() as usize,
            );
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"(".as_ptr());
        let mut first = true;
        for p in rt::each(
            vector_Parameter::begin_const(&raw const (*this).parameters_).__i_,
            vector_Parameter::end_const(&raw const (*this).parameters_).__i_,
        ) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
            }
            op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*p).type_);
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*p).name) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c" ".as_ptr()),
                    &raw const (*p).name,
                );
            }
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*p).default_value) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c" = ".as_ptr()),
                    &raw const (*p).default_value,
                );
            }
            first = false;
        }
        op_shl_char_traits_i8_i8_ptr(stream, c")".as_ptr());
        if Self::IsConst(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c" const".as_ptr());
        }
    }

    pub unsafe fn PrintDeclaration(this: *const Self, stream: *mut ostream, mut indentation: i32) {
        if indentation == Self::kAutomaticIndentation {
            indentation = if !(*this).owning_class_.is_null() { 2 } else { 0 };
        }
        Self::PrintDeclarationHeader(this, stream, indentation);
        op_shl_char_traits_i8_i8_ptr(stream, c";\n".as_ptr());
    }

    pub unsafe fn PrintDefinition(
        this: *const Self,
        stream: *mut ostream,
        builder: *const __Cr_function_703b7<*const __policy_storage, *mut ostream>,
        indentation: i32,
    ) {
        Self::PrintBeginDefinition(this, stream, indentation);
        if __Cr_function_703b7::<*const __policy_storage, *mut ostream>::to_bool(builder) {
            rt::ok!(__Cr_function_703b7::<*const __policy_storage, *mut ostream>::call_ostream_ref(builder, stream));
        }
        Self::PrintEndDefinition(this, stream, indentation);
    }

    pub unsafe fn PrintInlineDefinition(
        this: *const Self,
        stream: *mut ostream,
        builder: *const __Cr_function_703b7<*const __policy_storage, *mut ostream>,
        indentation: i32,
    ) {
        Self::PrintDeclarationHeader(this, stream, indentation);
        op_shl_char_traits_i8_i8_ptr(stream, c" {\n".as_ptr());
        if __Cr_function_703b7::<*const __policy_storage, *mut ostream>::to_bool(builder) {
            __Cr_function_703b7::<*const __policy_storage, *mut ostream>::call_ostream_ref(builder, stream);
        }
        Self::PrintEndDefinition(this, stream, indentation);
    }

    pub unsafe fn PrintBeginDefinition(this: *const Self, stream: *mut ostream, indentation: i32) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(stream, {
                            <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                                t_1.p(),
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_1.live()
                        }),
                        c"// ".as_ptr(),
                    ),
                    (*this).pos_,
                ),
                c"\n".as_ptr(),
            );
        }
        rt::local!(scope, basic_string<i8>);
        <basic_string<i8>>::ctor(scope);
        let _scope = rt::guard(scope);
        if !(*this).owning_class_.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(scope, {
                    Class::GetName(t_2.p(), (*this).owning_class_);
                    t_2.live()
                });
            }
            let mut class_template_parameters = rt::room!(vector_TemplateParameter);
            Class::GetTemplateParameters(&raw mut class_template_parameters, (*this).owning_class_);
            let _class_template_parameters = rt::guard(&raw mut class_template_parameters);
            if !vector_TemplateParameter::empty(&raw const class_template_parameters) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(stream, {
                        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                            t_3.p(),
                            indentation as usize,
                            b' ' as i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    });
                }
                op_shl_char_traits_i8_i8_ptr(stream, c"template<".as_ptr());
                <basic_string<i8>>::op_add_assign(scope, b'<' as i8);
                let mut first = true;
                for p in rt::each(
                    vector_TemplateParameter::begin_const(&raw const class_template_parameters).__i_,
                    vector_TemplateParameter::end_const(&raw const class_template_parameters).__i_,
                ) {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
                        <basic_string<i8>>::op_add_assign_i8_ptr(scope, c", ".as_ptr());
                    }
                    if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*p).type_) {
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(stream, c"class ".as_ptr()),
                            &raw const (*p).name,
                        );
                    } else {
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*p).type_),
                                c" ".as_ptr(),
                            ),
                            &raw const (*p).name,
                        );
                    }
                    <basic_string<i8>>::op_add_assign_string_ref(scope, &raw const (*p).name);
                    first = false;
                }
                op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
                <basic_string<i8>>::op_add_assign(scope, b'>' as i8);
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(scope, c"::".as_ptr());
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_i8_char_traits_i8_allocator_i8(stream, {
                            <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                                t_4.p(),
                                indentation as usize,
                                b' ' as i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        }),
                        &raw const (*this).return_type_,
                    ),
                    c" ".as_ptr(),
                ),
                scope,
            );
        }
        let begin: streampos = ostream::tellp(stream);
        op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*this).name_);
        let end: streampos = ostream::tellp(stream);
        if <__Cr_function_c4f7d<*mut ostream, usize>>::to_bool(&raw const (*this).kythe_cb_)
            && op_ne___mbstate_t(end, streampos::new(-1))
        {
            <__Cr_function_c4f7d<*mut ostream, usize>>::__Cr_call_T_T_T_const_53249(
                &raw const (*this).kythe_cb_,
                stream,
                begin.to_i64() as usize,
                end.to_i64() as usize,
            );
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"(".as_ptr());
        let mut first = true;
        for p in rt::each(
            vector_Parameter::begin_const(&raw const (*this).parameters_).__i_,
            vector_Parameter::end_const(&raw const (*this).parameters_).__i_,
        ) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
            }
            op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*p).type_);
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*p).name) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c" ".as_ptr()),
                    &raw const (*p).name,
                );
            }
            first = false;
        }
        op_shl_char_traits_i8_i8_ptr(stream, c")".as_ptr());
        if Self::IsConst(this) {
            op_shl_char_traits_i8_i8_ptr(stream, c" const".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(stream, c" {\n".as_ptr());
    }

    pub unsafe fn PrintEndDefinition(this: *const Self, stream: *mut ostream, indentation: i32) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(stream, {
                <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                    t_1.p(),
                    indentation as usize,
                    b' ' as i8,
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"}\n\n".as_ptr());
    }
}

impl File {
    pub unsafe fn BeginIncludeGuard(this: *mut Self, name: *const basic_string<i8>) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(Self::s(this), c"#ifndef ".as_ptr()),
                        name,
                    ),
                    c"\n#define ".as_ptr(),
                ),
                name,
            ),
            c"\n\n".as_ptr(),
        );
    }

    pub unsafe fn EndIncludeGuard(this: *mut Self, name: *const basic_string<i8>) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::s(this), c"#endif // ".as_ptr()),
                name,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn BeginNamespace(this: *mut Self, name: *mut basic_string<i8>) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::s(this), c"namespace ".as_ptr()),
                name,
            ),
            c" {\n".as_ptr(),
        );
        stack_string::push_string_ref(&raw mut (*this).namespaces_, name);
    }

    pub unsafe fn BeginNamespace_string(this: *mut Self, name0: *mut basic_string<i8>, name1: *mut basic_string<i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::BeginNamespace(this, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), name0);
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            Self::BeginNamespace(this, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), name1);
                t_2.live()
            });
        }
    }

    pub unsafe fn EndNamespace(this: *mut Self, name: *const basic_string<i8>) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::s(this), c"} // namespace ".as_ptr()),
                stack_string::__Cr_top_e26cd(&raw mut (*this).namespaces_),
            ),
            c"\n".as_ptr(),
        );
        stack_string::__Cr_pop_a2c83(&raw mut (*this).namespaces_);
    }

    pub unsafe fn EndNamespace_string_ref(
        this: *mut Self,
        name0: *const basic_string<i8>,
        name1: *const basic_string<i8>,
    ) {
        Self::EndNamespace(this, name1);
        Self::EndNamespace(this, name0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateParameter {
    pub name: basic_string<i8>,
    pub type_: basic_string<i8>,
}

impl rt::Destroy for TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemplateParameter) { TemplateParameter::dtor(this) }
}

impl TemplateParameter {
    #[inline]
    pub unsafe fn ctor_TemplateParameter_ref(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, &raw const (*p1).name);

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, &raw const (*p1).type_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);

        <basic_string<i8>>::ctor(&raw mut (*this).type_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Class {
    pub template_parameters_: vector_TemplateParameter,
    pub name_: basic_string<i8>,
}

impl rt::Destroy for Class {
    #[inline(always)]
    unsafe fn destroy(this: *mut Class) { Class::dtor(this) }
}

impl Class {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
        vector_TemplateParameter::__Cr_dtor_086b9(&raw mut (*this).template_parameters_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut basic_string<i8>) {
        (*this).template_parameters_ = vector_TemplateParameter::new();

        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
    }

    #[inline]
    pub unsafe fn ctor_vector_TemplateParameter(
        this: *mut Self,
        template_parameters: *mut vector_TemplateParameter,
        name: *mut basic_string<i8>,
    ) {
        (*this).template_parameters_ = vector_TemplateParameter::__Cr_new_T_8c437(template_parameters);

        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
    }

    #[inline]
    pub unsafe fn GetName(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).name_);
    }

    #[inline]
    pub unsafe fn GetTemplateParameters(ret: *mut vector_TemplateParameter, this: *const Self) {
        vector_TemplateParameter::ctor_vector_TemplateParameter_ref(ret, &raw const (*this).template_parameters_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub pos_: SourcePosition,
    pub owning_class_: *mut Class,
    pub description_: basic_string<i8>,
    pub name_: basic_string<i8>,
    pub return_type_: basic_string<i8>,
    pub parameters_: vector_Parameter,
    pub flags_: Flags<u32>,
    pub kythe_cb_: __Cr_function_c4f7d<*mut ostream, usize>,
}

impl rt::Destroy for Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut Function) { Function::dtor(this) }
}

pub type Function_FunctionFlag = u32;
impl Function {
    pub const kInline: Function_FunctionFlag = 1;
    pub const kV8Inline: Function_FunctionFlag = 3;
    pub const kConst: Function_FunctionFlag = 4;
    pub const kConstexpr: Function_FunctionFlag = 8;
    pub const kExport: Function_FunctionFlag = 0x10;
    pub const kStatic: Function_FunctionFlag = 0x20;
    pub const kOverride: Function_FunctionFlag = 0x40;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function_Parameter {
    pub type_: basic_string<i8>,
    pub name: basic_string<i8>,
    pub default_value: basic_string<i8>,
}

impl Function_Parameter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, &raw mut (*p1).type_);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).default_value, &raw mut (*p1).default_value);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).default_value);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_);
    }

    #[inline]
    pub unsafe fn ctor_string(
        this: *mut Self,
        type_: *mut basic_string<i8>,
        name: *mut basic_string<i8>,
        default_value: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, type_);

        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);

        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).default_value, default_value);
    }
}

impl Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, owning_class: *mut Class, name: *mut basic_string<i8>) {
        (*this).pos_ = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56();
        (*this).owning_class_ = owning_class;
        <basic_string<i8>>::ctor(&raw mut (*this).description_);

        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);

        <basic_string<i8>>::ctor(&raw mut (*this).return_type_);

        (*this).parameters_ = vector_Parameter::new();

        (*this).flags_ = <Flags<u32>>::base_new_fa6b1();
        (*this).kythe_cb_ = <__Cr_function_c4f7d<*mut ostream, usize>>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <__Cr_function_c4f7d<*mut ostream, usize>>::__Cr_dtor_f8eff(&raw mut (*this).kythe_cb_);
        vector_Parameter::__Cr_dtor_db582(&raw mut (*this).parameters_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).return_type_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).description_);
    }

    #[inline]
    pub unsafe fn DefaultGetter(
        ret: *mut Self,
        return_type: *mut basic_string<i8>,
        owner: *mut Class,
        name: *mut basic_string<i8>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::ctor(ret, owner, {
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
                t_1.live()
            });
        }
        let _getter = rt::guard(ret);
        {
            rt::temp!(t_2, basic_string<i8>);
            Self::SetReturnType(ret, {
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), return_type);
                t_2.live()
            });
        }
        Self::SetInline(ret, true);
        Self::SetConst(ret, true);
        core::mem::forget(_getter);
    }

    #[inline]
    pub unsafe fn SetFlag(this: *mut Self, flag: Function_FunctionFlag, value: bool) {
        <Flags<u32>>::set_FunctionFlag(&raw mut (*this).flags_, flag, value);
    }

    #[inline]
    pub unsafe fn HasFlag(this: *const Self, flag: Function_FunctionFlag) -> bool {
        base_op_and_T_T_26ac5((*this).flags_, flag).op_eq_FunctionFlag(flag)
    }

    #[inline]
    pub unsafe fn IsConst(this: *const Self) -> bool { Self::HasFlag(this, Self::kConst) }

    #[inline]
    pub unsafe fn IsConstexpr(this: *const Self) -> bool { Self::HasFlag(this, Self::kConstexpr) }

    #[inline]
    pub unsafe fn IsExport(this: *const Self) -> bool { Self::HasFlag(this, Self::kExport) }

    #[inline]
    pub unsafe fn IsInline(this: *const Self) -> bool { Self::HasFlag(this, Self::kInline) }

    #[inline]
    pub unsafe fn IsStatic(this: *const Self) -> bool { Self::HasFlag(this, Self::kStatic) }

    #[inline]
    pub unsafe fn IsV8Inline(this: *const Self) -> bool { Self::HasFlag(this, Self::kV8Inline) }

    #[inline]
    pub unsafe fn SetConst(this: *mut Self, v: bool) { Self::SetFlag(this, Self::kConst, v); }

    #[inline]
    pub unsafe fn SetInline(this: *mut Self, v: bool) { Self::SetFlag(this, Self::kInline, v); }

    #[inline]
    pub unsafe fn SetReturnType(this: *mut Self, return_type: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).return_type_, return_type);
    }

    #[inline]
    pub unsafe fn AddParameter(
        this: *mut Self,
        type_: *mut basic_string<i8>,
        name: *mut basic_string<i8>,
        default_value: *mut basic_string<i8>,
    ) {
        vector_Parameter::emplace_back_string_string_string(&raw mut (*this).parameters_, type_, name, default_value);
    }

    #[inline]
    pub unsafe fn GetParameterNames(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _names = rt::guard(ret);
        transform_9bee(
            vector_Parameter::begin_const(&raw const (*this).parameters_),
            vector_Parameter::end_const(&raw const (*this).parameters_),
            back_inserter::<vector_string>(ret),
            Function_GetParameterNames_Lambda { _empty: 0 },
        );
        core::mem::forget(_names);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function_GetParameterNames_Lambda {
    pub _empty: u8,
}

impl Function_GetParameterNames_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, p: *const Function_Parameter) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*p).name);
    }
}

impl Function {
    pub const kAutomaticIndentation: i32 = -1;

    #[inline]
    pub unsafe fn SetKytheCallback(this: *mut Self, cb: *mut __Cr_function_c4f7d<*mut ostream, usize>) {
        <__Cr_function_c4f7d<*mut ostream, usize>>::op_assign(&raw mut (*this).kythe_cb_, cb);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct File {
    pub stream_: *mut ostream,
    pub includes_: set_string,
    pub namespaces_: stack_string,
}

impl rt::Destroy for File {
    #[inline(always)]
    unsafe fn destroy(this: *mut File) { File::dtor(this) }
}

impl File {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        stack_string::__Cr_dtor_b1999(&raw mut (*this).namespaces_);
        set_string::__Cr_dtor_c3e43(&raw mut (*this).includes_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, stream: *mut ostream) {
        (*this).stream_ = stream;
        set_string::ctor(&raw mut (*this).includes_);

        (*this).namespaces_ = stack_string::new();
    }

    #[inline]
    pub unsafe fn op_shl<const N: usize>(this: *mut Self, value: *const [i8; N]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, value: *const i8) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, value: *const basic_string<i8>) -> *mut Self {
        op_shl_i8_char_traits_i8_allocator_i8(Self::s(this), value);
        this
    }

    #[inline]
    pub unsafe fn s(this: *mut Self) -> *mut ostream { (*this).stream_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub file_: *mut File,
    pub name_: basic_string<i8>,
}

impl IncludeGuardScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, file: *mut File, name: *mut basic_string<i8>) {
        (*this).file_ = file;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);

        File::BeginIncludeGuard((*this).file_, &raw const (*this).name_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).file_.is_null() {
            File::EndIncludeGuard((*this).file_, &raw const (*this).name_);
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
    }
}
