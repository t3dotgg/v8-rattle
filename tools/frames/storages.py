"""storages.py: changes a tree of Rattle's compiler, the current folder, so that it says what lies in each function's frame (taken.rs). Its machine code stays the same.
The compiler is only for looking. Run by make.sh, after Rattle's own tools/frames/hooks are in place."""

import os
import shutil

OPTIMIZING = 'compiler/backend/codegen/optimizing'
HOOKS = 'compiler/backend/hooks/src'


def change(path, *pairs):
    with open(path) as f:
        text = f.read()
    for old, new in pairs:
        assert text.count(old) == 1, f'{path} has this {text.count(old)} times, not once: {old}'
        text = text.replace(old, new)
    with open(path, 'w') as f:
        f.write(text)


shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'taken.rs'), f'{HOOKS}/taken.rt')
change(f'{HOOKS}/lib.rt',
       ('mod read;\n', 'mod read;\npub mod taken;\n'),
       ('    GENERATING.set(Generating::new(*id, function.body.clone()));\n', '    GENERATING.set(Generating::new(*id, function.body.clone()));\n    taken::start(id.to_bits());\n'),
       ('    with_generating(|it| it.follow_selection(function));\n', '    taken::selected(function);\n    with_generating(|it| it.follow_selection(function));\n'),
       ('    code: &object::Code,\n) {\n', '    code: &object::Code,\n) {\n    taken::finish(function.outgoing);\n'))

# Lowering gives each object its place.
change(f'{OPTIMIZING}/lowering/src/builder.rt',
       ('        in_area(start as i32)\n    }\n', '        in_area(hooks::taken::take(start, size) as i32)\n    }\n'),
       ('        self.pending.push(instruction);\n    }\n\n    /// The register that',
        '        if let Inst::Call { callee, .. } = &instruction {\n            hooks::taken::call(callee.id, self.depth);\n        }\n        self.pending.push(instruction);\n    }\n\n    /// The register that'))
change(f'{OPTIMIZING}/lowering/src/place/storage.rt',
       ('    pass.out.allocate(layout.size() / SHADOW + 1);\n', '    hooks::taken::next_is_unused();\n    pass.out.allocate(layout.size() / SHADOW + 1);\n'),
       ('    let room = out.allocate((size + slack).max(1));\n', '    hooks::taken::next_is_aligned(align);\n    let room = out.allocate((size + slack).max(1));\n'))
change(f'{OPTIMIZING}/lowering/src/statement/ended.rt',
       ('            out.allocate(gap as u64);\n', '            hooks::taken::next_is_unused();\n            out.allocate(gap as u64);\n'),
       ('    let room = out.allocate(8);\n', '    hooks::taken::next_is_unused();\n    let room = out.allocate(8);\n'))
for path, start in (('function.rt', '    let graph = out.finish(&parameters);\n'), ('shared.rt', '    let graph = out.finish(&parameters.registers);\n')):
    change(f'{OPTIMIZING}/lowering/src/{path}', (start, start.replace('let graph', 'let mut graph') + '    graph.area = hooks::taken::moved(graph.area);\n    hooks::taken::callees(&graph.callees);\n'))

# A pass that looks at 512 bytes of the room together finds the same things in the second code, too.
change(f'{OPTIMIZING}/passes/simplify/src/cleanup/forgotten.rt',
       ('    let first = addr.disp as u64;\n', '    let first = hooks::taken::before_spread(addr.disp as u64);\n'))
change(f'{OPTIMIZING}/passes/simplify/src/cleanup/forgotten/search.rt',
       ('addr.disp.unsigned_abs() & !7;', 'hooks::taken::before_spread(addr.disp.unsigned_abs() as u64) as u32 & !7;'))

# The last place where an address in the room for objects isn't yet one from `rsp`.
change(f'{OPTIMIZING}/x86/select/src/cx.rt',
       ('        Base::Area => sum += 8 * cx.out.outgoing as i64,\n', '        Base::Area => {\n            hooks::taken::named(sum);\n            sum += 8 * cx.out.outgoing as i64;\n        }\n'))
change(f'{OPTIMIZING}/emit/src/lib.rt',
       ('    let size = tables.laid_out.frame;\n', '    let size = tables.laid_out.frame;\n    hooks::taken::framed(size);\n'))
change(f'{OPTIMIZING}/worker/src/lib.rt',
       ('        let (shape, counts) = self.profile.counts(id);\n', '        hooks::taken::twice(|| {\n        let (shape, counts) = self.profile.counts(id);\n'),
       ('            &mut self.tables,\n        )\n', '            &mut self.tables,\n        )\n        })\n'))
# So that the instructions can be printed.
for path in ('x86/inst/src/lib.rt', 'x86/inst/src/vector.rt', 'x86/machine/src/lib.rt', 'codegen/optimizing/ir/low/src/lib.rt', 'codegen/optimizing/ir/ids/src/lib.rt'):
    with open(f'compiler/backend/{path}') as f:
        text = f.read()
    with open(f'compiler/backend/{path}', 'w') as f:
        f.write(text.replace('#[derive(Clone, Copy', '#[derive(Debug, Clone, Copy'))
for path, first in (('worker/BUILD.bazel', '        "//compiler/backend/abi/layout",\n'), ('x86/select/BUILD.bazel', '        "//compiler/backend/codegen/optimizing/ir/ids",\n')):
    change(f'{OPTIMIZING}/{path}', (first, first + '        "//compiler/backend/hooks",\n'))
