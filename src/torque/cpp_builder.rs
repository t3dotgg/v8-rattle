// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cpp-builder.cc, src/torque/cpp-builder.h

use crate::lib::__ios::fpos::streampos;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__algorithm::transform::transform_9bee;
use crate::src::torque::copies::lib::__functional::function::{__Cr_function_fn_43edc, __Cr_function_fn_be217};
use crate::src::torque::copies::lib::__ios::fpos::op_ne___mbstate_t;
use crate::src::torque::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_string;
use crate::src::torque::copies::lib::__vector::vector::{vector_Parameter, vector_TemplateParameter};
use crate::src::torque::copies::lib::stack::stack_string;
use crate::src::torque::copies::src::base::contextual::ContextualVariable_e4cb;
use crate::src::torque::copies::src::base::flags::{Flags_FunctionFlag_u32, op_and_Flags_FunctionFlag_u32_ref_FunctionFlag};
use crate::src::torque::source_positions::{SourcePosition, op_shl};

impl Function {
    pub unsafe fn PrintDeclarationHeader(this: *const Self, stream: *mut ostream, indentation: i32) {
        if !string::empty(&raw const (*this).description_) {
            {
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(stream, {
                                string::ctor_0_usize(
                                    t_1.p(),
                                    indentation as usize,
                                    b' ' as i8,
                                    rt::zeroed!(allocator_i8),
                                );
                                t_1.live()
                            }),
                            c"// ".as_ptr(),
                        ),
                        &raw const (*this).description_,
                    ),
                    c"\n".as_ptr(),
                )
            };
        }
        {
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(stream, {
                            string::ctor_0_usize(t_2.p(), indentation as usize, b' ' as i8, rt::zeroed!(allocator_i8));
                            t_2.live()
                        }),
                        c"// ".as_ptr(),
                    ),
                    (*this).pos_,
                ),
                c"\n".as_ptr(),
            )
        };
        {
            rt::temp!(t_3, string);
            op_shl_i8_char_traits_i8_allocator_i8(stream, {
                string::ctor_0_usize(t_3.p(), indentation as usize, b' ' as i8, rt::zeroed!(allocator_i8));
                t_3.live()
            })
        };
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
        let begin = ostream::tellp(stream);
        op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*this).name_);
        let end = ostream::tellp(stream);
        if __Cr_function_fn_be217::to_bool(&raw const (*this).kythe_cb_) && op_ne___mbstate_t(end, streampos::new(-1)) {
            __Cr_function_fn_be217::call(
                &raw const (*this).kythe_cb_,
                stream,
                begin.__Cr_to_i64_const_f5533() as usize,
                end.__Cr_to_i64_const_f5533() as usize,
            );
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"(".as_ptr());
        let mut first: bool = true;
        for p in rt::each(
            vector_Parameter::begin(&raw const (*this).parameters_).__i_,
            vector_Parameter::end_const(&raw const (*this).parameters_).__i_,
        ) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
            }
            op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*p).type_);
            if !string::empty(&raw const (*p).name) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c" ".as_ptr()),
                    &raw const (*p).name,
                );
            }
            if !string::empty(&raw const (*p).default_value) {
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
        builder: *const __Cr_function_fn_43edc,
        indentation: i32,
    ) {
        Self::PrintBeginDefinition(this, stream, indentation);
        if __Cr_function_fn_43edc::to_bool(builder) {
            rt::ok!(__Cr_function_fn_43edc::call(builder, stream));
        }
        Self::PrintEndDefinition(this, stream, indentation);
    }

    pub unsafe fn PrintInlineDefinition(
        this: *const Self,
        stream: *mut ostream,
        builder: *const __Cr_function_fn_43edc,
        indentation: i32,
    ) {
        Self::PrintDeclarationHeader(this, stream, indentation);
        op_shl_char_traits_i8_i8_ptr(stream, c" {\n".as_ptr());
        if __Cr_function_fn_43edc::to_bool(builder) {
            __Cr_function_fn_43edc::call(builder, stream);
        }
        Self::PrintEndDefinition(this, stream, indentation);
    }

    pub unsafe fn PrintBeginDefinition(this: *const Self, stream: *mut ostream, indentation: i32) {
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(stream, {
                            string::ctor_0_usize(t_1.p(), indentation as usize, b' ' as i8, rt::zeroed!(allocator_i8));
                            t_1.live()
                        }),
                        c"// ".as_ptr(),
                    ),
                    (*this).pos_,
                ),
                c"\n".as_ptr(),
            )
        };
        let mut scope = rt::room!(string);
        string::ctor(&raw mut scope);
        let _scope = rt::guard(&raw mut scope);
        if !(*this).owning_class_.is_null() {
            {
                rt::temp!(t_2, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut scope, {
                    Class::GetName(t_2.p(), (*this).owning_class_);
                    t_2.live()
                })
            };
            let mut class_template_parameters = rt::room!(vector_TemplateParameter);
            Class::GetTemplateParameters(&raw mut class_template_parameters, (*this).owning_class_);
            let _class_template_parameters = rt::guard(&raw mut class_template_parameters);
            if !vector_TemplateParameter::empty(&raw const class_template_parameters) {
                {
                    rt::temp!(t_3, string);
                    op_shl_i8_char_traits_i8_allocator_i8(stream, {
                        string::ctor_0_usize(t_3.p(), indentation as usize, b' ' as i8, rt::zeroed!(allocator_i8));
                        t_3.live()
                    })
                };
                op_shl_char_traits_i8_i8_ptr(stream, c"template<".as_ptr());
                string::op_add_assign(&raw mut scope, b'<' as i8);
                let mut first: bool = true;
                for p in rt::each(
                    vector_TemplateParameter::begin(&raw const class_template_parameters).__i_,
                    vector_TemplateParameter::end(&raw const class_template_parameters).__i_,
                ) {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
                        string::op_add_assign_i8_ptr(&raw mut scope, c", ".as_ptr());
                    }
                    if string::empty(&raw const (*p).type_) {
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
                    string::op_add_assign_string_ref(&raw mut scope, &raw const (*p).name);
                    first = false;
                }
                op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
                string::op_add_assign(&raw mut scope, b'>' as i8);
            }
            string::op_add_assign_i8_ptr(&raw mut scope, c"::".as_ptr());
        }
        {
            rt::temp!(t_4, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_i8_char_traits_i8_allocator_i8(stream, {
                            string::ctor_0_usize(t_4.p(), indentation as usize, b' ' as i8, rt::zeroed!(allocator_i8));
                            t_4.live()
                        }),
                        &raw const (*this).return_type_,
                    ),
                    c" ".as_ptr(),
                ),
                &raw const scope,
            )
        };
        let begin = ostream::tellp(stream);
        op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*this).name_);
        let end = ostream::tellp(stream);
        if __Cr_function_fn_be217::to_bool(&raw const (*this).kythe_cb_) && op_ne___mbstate_t(end, streampos::new(-1)) {
            __Cr_function_fn_be217::call(
                &raw const (*this).kythe_cb_,
                stream,
                begin.__Cr_to_i64_const_f5533() as usize,
                end.__Cr_to_i64_const_f5533() as usize,
            );
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"(".as_ptr());
        let mut first: bool = true;
        for p in rt::each(
            vector_Parameter::begin(&raw const (*this).parameters_).__i_,
            vector_Parameter::end_const(&raw const (*this).parameters_).__i_,
        ) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
            }
            op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const (*p).type_);
            if !string::empty(&raw const (*p).name) {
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
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(stream, {
                string::ctor_0_usize(t_1.p(), indentation as usize, b' ' as i8, rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        op_shl_char_traits_i8_i8_ptr(stream, c"}\n\n".as_ptr());
    }
}

impl File {
    pub unsafe fn BeginIncludeGuard(this: *mut Self, name: *const string) {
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

    pub unsafe fn EndIncludeGuard(this: *mut Self, name: *const string) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::s(this), c"#endif // ".as_ptr()),
                name,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn BeginNamespace(this: *mut Self, name: *mut string) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::s(this), c"namespace ".as_ptr()),
                name,
            ),
            c" {\n".as_ptr(),
        );
        stack_string::push(&raw mut (*this).namespaces_, name);
    }

    pub unsafe fn BeginNamespace_string(this: *mut Self, name0: *mut string, name1: *mut string) {
        {
            rt::temp!(t_1, string);
            Self::BeginNamespace(this, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), name0);
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, string);
            Self::BeginNamespace(this, {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), name1);
                t_2.live()
            });
        }
    }

    pub unsafe fn EndNamespace(this: *mut Self, name: *const string) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::s(this), c"} // namespace ".as_ptr()),
                stack_string::top(&raw mut (*this).namespaces_),
            ),
            c"\n".as_ptr(),
        );
        stack_string::pop(&raw mut (*this).namespaces_);
    }

    pub unsafe fn EndNamespace_string_ref(this: *mut Self, name0: *const string, name1: *const string) {
        Self::EndNamespace(this, name1);
        Self::EndNamespace(this, name0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateParameter {
    pub name: string,
    pub type_: string,
}

impl rt::Destroy for TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemplateParameter) { TemplateParameter::dtor(this) }
}

impl TemplateParameter {
    #[inline]
    pub unsafe fn ctor_TemplateParameter_ref(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, &raw const (*p1).name);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, &raw const (*p1).type_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).type_);
        string::dtor(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
        string::ctor(&raw mut (*this).type_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Class {
    pub template_parameters_: vector_TemplateParameter,
    pub name_: string,
}

impl rt::Destroy for Class {
    #[inline(always)]
    unsafe fn destroy(this: *mut Class) { Class::dtor(this) }
}

impl Class {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).name_);
        vector_TemplateParameter::dtor(&raw mut (*this).template_parameters_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut string) {
        (*this).template_parameters_ = vector_TemplateParameter::new();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
    }

    #[inline]
    pub unsafe fn ctor_vector_TemplateParameter(
        this: *mut Self,
        template_parameters: *mut vector_TemplateParameter,
        name: *mut string,
    ) {
        (*this).template_parameters_ = vector_TemplateParameter::new_vector_TemplateParameter_ref(template_parameters);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
    }

    #[inline]
    pub unsafe fn GetName(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).name_);
    }

    #[inline]
    pub unsafe fn GetTemplateParameters(ret: *mut vector_TemplateParameter, this: *const Self) {
        vector_TemplateParameter::ctor(ret, &raw const (*this).template_parameters_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub pos_: SourcePosition,
    pub owning_class_: *mut Class,
    pub description_: string,
    pub name_: string,
    pub return_type_: string,
    pub parameters_: vector_Parameter,
    pub flags_: Flags_FunctionFlag_u32,
    pub kythe_cb_: __Cr_function_fn_be217,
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
    pub type_: string,
    pub name: string,
    pub default_value: string,
}

impl Function_Parameter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, &raw mut (*p1).type_);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).default_value, &raw mut (*p1).default_value);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).default_value);
        string::dtor(&raw mut (*this).name);
        string::dtor(&raw mut (*this).type_);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, type_: *mut string, name: *mut string, default_value: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, type_);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).default_value, default_value);
    }
}

impl Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, owning_class: *mut Class, name: *mut string) {
        (*this).pos_ = *ContextualVariable_e4cb::Get();
        (*this).owning_class_ = owning_class;
        string::ctor(&raw mut (*this).description_);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
        string::ctor(&raw mut (*this).return_type_);
        (*this).parameters_ = vector_Parameter::new();
        (*this).flags_ = Flags_FunctionFlag_u32::new();
        (*this).kythe_cb_ = __Cr_function_fn_be217::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_be217::dtor(&raw mut (*this).kythe_cb_);
        vector_Parameter::dtor(&raw mut (*this).parameters_);
        string::dtor(&raw mut (*this).return_type_);
        string::dtor(&raw mut (*this).name_);
        string::dtor(&raw mut (*this).description_);
    }

    #[inline]
    pub unsafe fn DefaultGetter(ret: *mut Self, return_type: *mut string, owner: *mut Class, name: *mut string) {
        {
            rt::temp!(t_1, string);
            Self::ctor(ret, owner, {
                string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
                t_1.live()
            });
        }
        let _getter = rt::guard(ret);
        {
            rt::temp!(t_2, string);
            Self::SetReturnType(ret, {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), return_type);
                t_2.live()
            });
        }
        Self::SetInline(ret, true);
        Self::SetConst(ret, true);
        _getter.forget();
    }

    #[inline]
    pub unsafe fn SetFlag(this: *mut Self, flag: Function_FunctionFlag, value: bool) {
        Flags_FunctionFlag_u32::set(&raw mut (*this).flags_, flag, value);
    }

    #[inline]
    pub unsafe fn HasFlag(this: *const Self, flag: Function_FunctionFlag) -> bool {
        op_and_Flags_FunctionFlag_u32_ref_FunctionFlag((*this).flags_, flag).op_eq(flag)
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
    pub unsafe fn SetReturnType(this: *mut Self, return_type: *mut string) {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).return_type_, return_type);
    }

    #[inline]
    pub unsafe fn AddParameter(this: *mut Self, type_: *mut string, name: *mut string, default_value: *mut string) {
        vector_Parameter::emplace_back_string_string_string(&raw mut (*this).parameters_, type_, name, default_value);
    }

    #[inline]
    pub unsafe fn GetParameterNames(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        transform_9bee(
            vector_Parameter::begin(&raw const (*this).parameters_),
            vector_Parameter::end_const(&raw const (*this).parameters_),
            back_inserter_vector_string(ret),
            Function_GetParameterNames_Lambda { _empty: 0 },
        );
        _names.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function_GetParameterNames_Lambda {
    pub _empty: u8,
}

impl Function_GetParameterNames_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, p: *const Function_Parameter) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*p).name);
    }
}

impl Function {
    pub const kAutomaticIndentation: i32 = -1;

    #[inline]
    pub unsafe fn SetKytheCallback(this: *mut Self, cb: *mut __Cr_function_fn_be217) {
        __Cr_function_fn_be217::op_assign(&raw mut (*this).kythe_cb_, cb);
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
        stack_string::dtor(&raw mut (*this).namespaces_);
        set_string::__Cr_dtor_c3e43(&raw mut (*this).includes_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, stream: *mut ostream) {
        (*this).stream_ = stream;
        set_string::__Cr_ctor_0ca7a(&raw mut (*this).includes_);
        (*this).namespaces_ = stack_string::new();
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_e63c5(this: *mut Self, value: *const [i8; 10]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_c1217(this: *mut Self, value: *const [i8; 11]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_398b8(this: *mut Self, value: *const [i8; 23]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_9bb7a(this: *mut Self, value: *const [i8; 2]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_59c9b(this: *mut Self, value: *const [i8; 50]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_c80a3(this: *mut Self, value: *const [i8; 54]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn cpp_op_shl_i8_array_i8_array_ref_194_8a6ed(this: *mut Self, value: *const [i8; 6]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, value: *const i8) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(Self::s(this), value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, value: *const string) -> *mut Self {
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
    pub name_: string,
}

impl IncludeGuardScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, file: *mut File, name: *mut string) {
        (*this).file_ = file;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
        File::BeginIncludeGuard((*this).file_, &raw const (*this).name_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).file_.is_null() {
            File::EndIncludeGuard((*this).file_, &raw const (*this).name_);
        }
        string::dtor(&raw mut (*this).name_);
    }
}
