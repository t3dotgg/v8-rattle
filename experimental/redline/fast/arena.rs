// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/arena.cc, experimental/redline/fast/arena.h

use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, BlockStatement, CallExpression, ClassBody,
    FunctionDeclaration, FunctionExpression, NativeCallExpression, NewExpression, ObjectExpression, ObjectPattern,
    Program, SequenceExpression, StaticBlock, StringLiteral, SwitchCase, SwitchStatement, TemplateElement,
    TemplateLiteral, VariableDeclaration,
};
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use rt::{Place as _, Ptr, Text as _};

/// A bump allocator owning every node of one program. Objects allocated here
/// live as long as the arena; objects with non-trivial destructors are
/// destroyed when the arena dies (in reverse allocation order). Mutators are
/// therefore free to detach subtrees and forget about them.
///
/// Memory comes in fixed-size segments that are recycled through a per-thread
/// pool (see arena.cc): a fuzzing worker creates and drops thousands of trees
/// per second, and with the pool a tree costs bump allocation only, no trips
/// to malloc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena {
    pub segments: vector<ArenaSegment, allocator<ArenaSegment>>,
    pub destructors: vector<ArenaDestructor, allocator<ArenaDestructor>>,
    pub cursor: Ptr<i8>,
    pub limit: Ptr<i8>,
    pub bytes_allocated: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaDestructor {
    pub object: Ptr<rt::c_void>,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaSegment {
    pub memory: Ptr<i8>,
    pub size: usize,
}

impl Arena {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            segments: vector::new(),
            destructors: vector::new(),
            cursor: Ptr::null(),
            limit: Ptr::null(),
            bytes_allocated: 0,
        }
    }

    #[inline]
    pub unsafe fn make_array_expression_2(&self, args: Ptr<ArrayExpression>) -> Ptr<ArrayExpression> {
        let memory = self.allocate(size_of::<ArrayExpression>(), align_of::<ArrayExpression>());
        let object = rt::new_at(memory.cast::<ArrayExpression>(), ArrayExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ArrayExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_array_expression(&self) -> Ptr<ArrayExpression> {
        let memory = self.allocate(size_of::<ArrayExpression>(), align_of::<ArrayExpression>());
        let object = rt::new_at(memory.cast::<ArrayExpression>(), ArrayExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ArrayExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_array_pattern_2(&self, args: Ptr<ArrayPattern>) -> Ptr<ArrayPattern> {
        let memory = self.allocate(size_of::<ArrayPattern>(), align_of::<ArrayPattern>());
        let object = rt::new_at(memory.cast::<ArrayPattern>(), ArrayPattern::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ArrayPattern>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_array_pattern(&self) -> Ptr<ArrayPattern> {
        let memory = self.allocate(size_of::<ArrayPattern>(), align_of::<ArrayPattern>());
        let object = rt::new_at(memory.cast::<ArrayPattern>(), ArrayPattern::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ArrayPattern>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_arrow_function_expression_2(
        &self,
        args: Ptr<ArrowFunctionExpression>,
    ) -> Ptr<ArrowFunctionExpression> {
        let memory = self.allocate(size_of::<ArrowFunctionExpression>(), align_of::<ArrowFunctionExpression>());
        let object = rt::new_at(memory.cast::<ArrowFunctionExpression>(), ArrowFunctionExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ArrowFunctionExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_arrow_function_expression(&self) -> Ptr<ArrowFunctionExpression> {
        let memory = self.allocate(size_of::<ArrowFunctionExpression>(), align_of::<ArrowFunctionExpression>());
        let object = rt::new_at(memory.cast::<ArrowFunctionExpression>(), ArrowFunctionExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ArrowFunctionExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make<T: Copy>(&self, args: Ptr<T>) -> Ptr<T> {
        let memory = self.allocate(size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory.cast::<T>(), *args);
        object
    }

    #[inline]
    pub unsafe fn make_2<T: Copy>(&self) -> Ptr<T>
    where
        T: New,
    {
        let memory = self.allocate(size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory.cast::<T>(), <T as New>::new());
        object
    }

    #[inline]
    pub unsafe fn make_block_statement_2(&self, args: Ptr<BlockStatement>) -> Ptr<BlockStatement> {
        let memory = self.allocate(size_of::<BlockStatement>(), align_of::<BlockStatement>());
        let object = rt::new_at(memory.cast::<BlockStatement>(), BlockStatement::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<BlockStatement>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_block_statement(&self) -> Ptr<BlockStatement> {
        let memory = self.allocate(size_of::<BlockStatement>(), align_of::<BlockStatement>());
        let object = rt::new_at(memory.cast::<BlockStatement>(), BlockStatement::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<BlockStatement>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_call_expression_2(&self, args: Ptr<CallExpression>) -> Ptr<CallExpression> {
        let memory = self.allocate(size_of::<CallExpression>(), align_of::<CallExpression>());
        let object = rt::new_at(memory.cast::<CallExpression>(), CallExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<CallExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_call_expression(&self) -> Ptr<CallExpression> {
        let memory = self.allocate(size_of::<CallExpression>(), align_of::<CallExpression>());
        let object = rt::new_at(memory.cast::<CallExpression>(), CallExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<CallExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_class_body_2(&self, args: Ptr<ClassBody>) -> Ptr<ClassBody> {
        let memory = self.allocate(size_of::<ClassBody>(), align_of::<ClassBody>());
        let object = rt::new_at(memory.cast::<ClassBody>(), ClassBody::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ClassBody>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_class_body(&self) -> Ptr<ClassBody> {
        let memory = self.allocate(size_of::<ClassBody>(), align_of::<ClassBody>());
        let object = rt::new_at(memory.cast::<ClassBody>(), ClassBody::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ClassBody>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_function_declaration_2(&self, args: Ptr<FunctionDeclaration>) -> Ptr<FunctionDeclaration> {
        let memory = self.allocate(size_of::<FunctionDeclaration>(), align_of::<FunctionDeclaration>());
        let object = rt::new_at(memory.cast::<FunctionDeclaration>(), FunctionDeclaration::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<FunctionDeclaration>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_function_declaration(&self) -> Ptr<FunctionDeclaration> {
        let memory = self.allocate(size_of::<FunctionDeclaration>(), align_of::<FunctionDeclaration>());
        let object = rt::new_at(memory.cast::<FunctionDeclaration>(), FunctionDeclaration::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<FunctionDeclaration>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_function_expression_2(&self, args: Ptr<FunctionExpression>) -> Ptr<FunctionExpression> {
        let memory = self.allocate(size_of::<FunctionExpression>(), align_of::<FunctionExpression>());
        let object = rt::new_at(memory.cast::<FunctionExpression>(), FunctionExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<FunctionExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_function_expression(&self) -> Ptr<FunctionExpression> {
        let memory = self.allocate(size_of::<FunctionExpression>(), align_of::<FunctionExpression>());
        let object = rt::new_at(memory.cast::<FunctionExpression>(), FunctionExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<FunctionExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_native_call_expression_2(&self, args: Ptr<NativeCallExpression>) -> Ptr<NativeCallExpression> {
        let memory = self.allocate(size_of::<NativeCallExpression>(), align_of::<NativeCallExpression>());
        let object = rt::new_at(memory.cast::<NativeCallExpression>(), NativeCallExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<NativeCallExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_native_call_expression(&self) -> Ptr<NativeCallExpression> {
        let memory = self.allocate(size_of::<NativeCallExpression>(), align_of::<NativeCallExpression>());
        let object = rt::new_at(memory.cast::<NativeCallExpression>(), NativeCallExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<NativeCallExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_new_expression_2(&self, args: Ptr<NewExpression>) -> Ptr<NewExpression> {
        let memory = self.allocate(size_of::<NewExpression>(), align_of::<NewExpression>());
        let object = rt::new_at(memory.cast::<NewExpression>(), NewExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<NewExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_new_expression(&self) -> Ptr<NewExpression> {
        let memory = self.allocate(size_of::<NewExpression>(), align_of::<NewExpression>());
        let object = rt::new_at(memory.cast::<NewExpression>(), NewExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<NewExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_object_expression_2(&self, args: Ptr<ObjectExpression>) -> Ptr<ObjectExpression> {
        let memory = self.allocate(size_of::<ObjectExpression>(), align_of::<ObjectExpression>());
        let object = rt::new_at(memory.cast::<ObjectExpression>(), ObjectExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ObjectExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_object_expression(&self) -> Ptr<ObjectExpression> {
        let memory = self.allocate(size_of::<ObjectExpression>(), align_of::<ObjectExpression>());
        let object = rt::new_at(memory.cast::<ObjectExpression>(), ObjectExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ObjectExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_object_pattern_2(&self, args: Ptr<ObjectPattern>) -> Ptr<ObjectPattern> {
        let memory = self.allocate(size_of::<ObjectPattern>(), align_of::<ObjectPattern>());
        let object = rt::new_at(memory.cast::<ObjectPattern>(), ObjectPattern::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ObjectPattern>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_object_pattern(&self) -> Ptr<ObjectPattern> {
        let memory = self.allocate(size_of::<ObjectPattern>(), align_of::<ObjectPattern>());
        let object = rt::new_at(memory.cast::<ObjectPattern>(), ObjectPattern::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<ObjectPattern>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_program_2(&self, args: Ptr<Program>) -> Ptr<Program> {
        let memory = self.allocate(size_of::<Program>(), align_of::<Program>());
        let object = rt::new_at(memory.cast::<Program>(), Program::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<Program>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_program(&self) -> Ptr<Program> {
        let memory = self.allocate(size_of::<Program>(), align_of::<Program>());
        let object = rt::new_at(memory.cast::<Program>(), Program::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<Program>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_sequence_expression_2(&self, args: Ptr<SequenceExpression>) -> Ptr<SequenceExpression> {
        let memory = self.allocate(size_of::<SequenceExpression>(), align_of::<SequenceExpression>());
        let object = rt::new_at(memory.cast::<SequenceExpression>(), SequenceExpression::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<SequenceExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_sequence_expression(&self) -> Ptr<SequenceExpression> {
        let memory = self.allocate(size_of::<SequenceExpression>(), align_of::<SequenceExpression>());
        let object = rt::new_at(memory.cast::<SequenceExpression>(), SequenceExpression::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<SequenceExpression>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_static_block_2(&self, args: Ptr<StaticBlock>) -> Ptr<StaticBlock> {
        let memory = self.allocate(size_of::<StaticBlock>(), align_of::<StaticBlock>());
        let object = rt::new_at(memory.cast::<StaticBlock>(), StaticBlock::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<StaticBlock>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_static_block(&self) -> Ptr<StaticBlock> {
        let memory = self.allocate(size_of::<StaticBlock>(), align_of::<StaticBlock>());
        let object = rt::new_at(memory.cast::<StaticBlock>(), StaticBlock::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<StaticBlock>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_string_literal_2(&self, args: Ptr<StringLiteral>) -> Ptr<StringLiteral> {
        let memory = self.allocate(size_of::<StringLiteral>(), align_of::<StringLiteral>());
        let object = rt::new_at(memory.cast::<StringLiteral>(), StringLiteral::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<StringLiteral>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_string_literal(&self) -> Ptr<StringLiteral> {
        let memory = self.allocate(size_of::<StringLiteral>(), align_of::<StringLiteral>());
        let object = rt::new_at(memory.cast::<StringLiteral>(), StringLiteral::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<StringLiteral>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_switch_case_2(&self, args: Ptr<SwitchCase>) -> Ptr<SwitchCase> {
        let memory = self.allocate(size_of::<SwitchCase>(), align_of::<SwitchCase>());
        let object = rt::new_at(memory.cast::<SwitchCase>(), SwitchCase::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<SwitchCase>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_switch_case(&self) -> Ptr<SwitchCase> {
        let memory = self.allocate(size_of::<SwitchCase>(), align_of::<SwitchCase>());
        let object = rt::new_at(memory.cast::<SwitchCase>(), SwitchCase::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<SwitchCase>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_switch_statement_2(&self, args: Ptr<SwitchStatement>) -> Ptr<SwitchStatement> {
        let memory = self.allocate(size_of::<SwitchStatement>(), align_of::<SwitchStatement>());
        let object = rt::new_at(memory.cast::<SwitchStatement>(), SwitchStatement::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<SwitchStatement>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_switch_statement(&self) -> Ptr<SwitchStatement> {
        let memory = self.allocate(size_of::<SwitchStatement>(), align_of::<SwitchStatement>());
        let object = rt::new_at(memory.cast::<SwitchStatement>(), SwitchStatement::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<SwitchStatement>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_template_element_2(&self, args: Ptr<TemplateElement>) -> Ptr<TemplateElement> {
        let memory = self.allocate(size_of::<TemplateElement>(), align_of::<TemplateElement>());
        let object = rt::new_at(memory.cast::<TemplateElement>(), TemplateElement::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<TemplateElement>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_template_element(&self) -> Ptr<TemplateElement> {
        let memory = self.allocate(size_of::<TemplateElement>(), align_of::<TemplateElement>());
        let object = rt::new_at(memory.cast::<TemplateElement>(), TemplateElement::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<TemplateElement>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_template_literal_2(&self, args: Ptr<TemplateLiteral>) -> Ptr<TemplateLiteral> {
        let memory = self.allocate(size_of::<TemplateLiteral>(), align_of::<TemplateLiteral>());
        let object = rt::new_at(memory.cast::<TemplateLiteral>(), TemplateLiteral::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<TemplateLiteral>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_template_literal(&self) -> Ptr<TemplateLiteral> {
        let memory = self.allocate(size_of::<TemplateLiteral>(), align_of::<TemplateLiteral>());
        let object = rt::new_at(memory.cast::<TemplateLiteral>(), TemplateLiteral::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<TemplateLiteral>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_variable_declaration_2(&self, args: Ptr<VariableDeclaration>) -> Ptr<VariableDeclaration> {
        let memory = self.allocate(size_of::<VariableDeclaration>(), align_of::<VariableDeclaration>());
        let object = rt::new_at(memory.cast::<VariableDeclaration>(), VariableDeclaration::new_copy(args));
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<VariableDeclaration>().destroy();
            }),
        });
        object
    }

    #[inline]
    pub unsafe fn make_variable_declaration(&self) -> Ptr<VariableDeclaration> {
        let memory = self.allocate(size_of::<VariableDeclaration>(), align_of::<VariableDeclaration>());
        let object = rt::new_at(memory.cast::<VariableDeclaration>(), VariableDeclaration::new());
        self.destructors.push_back_move(ArenaDestructor {
            object: object.cast(),
            destroy: Some(|p: *mut rt::c_void| {
                let p = Ptr::new(p);
                p.cast::<VariableDeclaration>().destroy();
            }),
        });
        object
    }

    /// Size of a pooled segment; requests larger than this get a segment of
    /// their own that is not pooled.
    pub const SEGMENT_SIZE: usize = 64 * 1024;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

/// Segments of SEGMENT_SIZE released by dead arenas, kept for reuse by the
/// thread that freed them. Bounded so that a thread which only frees (e.g. the
/// coordinator evicting corpus programs) cannot hoard memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentPool {
    pub free: vector<Ptr<i8>, allocator<Ptr<i8>>>,
}

impl SegmentPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { free: vector::new() } }

    /// 4 MB per thread
    pub const MAX_SEGMENTS: usize = 64;

    #[inline]
    pub unsafe fn take(&self) -> Ptr<i8> {
        if self.free.empty() {
            return rt::operator_new_array(Arena::SEGMENT_SIZE * size_of::<i8>()).cast();
        }
        let segment = *self.free.back_mut();
        self.free.pop_back();
        segment
    }

    #[inline]
    pub unsafe fn give(&self, segment: Ptr<i8>) {
        if self.free.size() >= Self::MAX_SEGMENTS {
            if !segment.is_null() {
                rt::operator_delete_array(segment.cast::<rt::c_void>());
            }
            return;
        }
        self.free.push_back_copy(segment);
    }
}

pub unsafe fn thread_pool() -> Ptr<SegmentPool> {
    // Deliberately leaked: an arena with static storage duration may be
    // destroyed after the thread's thread_local objects, and must still find
    // a live pool. Threads are long-lived in redline, so nothing accumulates.
    if !*THREAD_POOL_POOL_GUARD.p() {
        *THREAD_POOL_POOL.p().m() =
            rt::new_at(rt::operator_new(size_of::<SegmentPool>()).cast::<SegmentPool>(), SegmentPool::new());
        *THREAD_POOL_POOL_GUARD.p().m() = true;
    }
    *THREAD_POOL_POOL.p()
}

/// Deliberately leaked: an arena with static storage duration may be
/// destroyed after the thread's thread_local objects, and must still find
/// a live pool. Threads are long-lived in redline, so nothing accumulates.
rt::thread_local! { pub static THREAD_POOL_POOL: Ptr<SegmentPool>; }

rt::thread_local! { pub static THREAD_POOL_POOL_GUARD: bool; }

impl Arena {
    pub unsafe fn destroy(&self) {
        let it = self.destructors.rbegin_mut();
        while ne_ptr___wrap_iter(it, self.destructors.rend_mut()) {
            rt::known(it.arrow().destroy)(it.arrow().object.raw());
            it.inc();
        }
        for segment in rt::each(self.segments.begin_mut().__i, self.segments.end_mut().__i) {
            if segment.size == Self::SEGMENT_SIZE {
                thread_pool().give(segment.memory);
            } else if !segment.memory.is_null() {
                rt::operator_delete_array(segment.memory.cast::<rt::c_void>());
            }
        }
        self.destructors.destroy();
        self.segments.destroy();
    }

    pub unsafe fn allocate(&self, mut size: usize, alignment: usize) -> Ptr<rt::c_void> {
        if size == 0 {
            size = 1;
        }
        let mut aligned =
            (self.cursor.raw() as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        if self.cursor.is_null() || aligned.wrapping_add(size) > self.limit.raw() as usize {
            let segment: ArenaSegment = if size.wrapping_add(alignment) <= Self::SEGMENT_SIZE {
                ArenaSegment { memory: thread_pool().take(), size: Self::SEGMENT_SIZE }
            } else {
                ArenaSegment {
                    memory: rt::operator_new_array(rt::array_size::<i8>(size.wrapping_add(alignment), 0)).cast(),
                    size: size.wrapping_add(alignment),
                }
            };
            self.segments.push_back_copy(segment);
            self.m().cursor = segment.memory;
            self.m().limit = self.cursor.add(segment.size);
            aligned = (self.cursor.raw() as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        }
        // Pointer arithmetic on an aligned bump allocator: the alignment is
        // computed on the integer value of the cursor, so the round-trip through
        // uintptr_t is intentional.
        self.m().cursor = Ptr::new(aligned.wrapping_add(size) as *mut i8); // NOLINT(performance-no-int-to-ptr)
        self.m().bytes_allocated = self.bytes_allocated.wrapping_add(size);
        // NOLINT(performance-no-int-to-ptr)
        Ptr::new(aligned as *mut rt::c_void)
    }

    /// Copies `text` into the arena; the returned view lives as long as it.
    pub unsafe fn copy_string(&self, text: string_view) -> string_view {
        if text.empty() {
            return string_view::new();
        }
        let memory = self.allocate(text.size(), 1).cast::<i8>();
        memcpy(memory.raw() as *mut rt::c_void, text.data().raw() as *const rt::c_void, text.size());
        string_view::with_value(memory, text.size())
    }
}
