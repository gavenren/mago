use mago_allocator::Arena;
use mago_syntax::cst::Node;

use crate::context::LintContext;

/// Check if the current statement is the whole body of its parent, without braces around it.
///
/// Such a statement cannot be deleted, as the parent would take the next statement as its body.
pub fn is_braceless_body<A>(ctx: &LintContext<'_, '_, A>) -> bool
where
    A: Arena,
{
    matches!(
        ctx.get_nth_parent(1),
        Some(
            Node::WhileBody(_)
                | Node::ForBody(_)
                | Node::ForeachBody(_)
                | Node::DeclareBody(_)
                | Node::DoWhile(_)
                | Node::IfStatementBody(_)
                | Node::IfStatementBodyElseIfClause(_)
                | Node::IfStatementBodyElseClause(_)
        )
    )
}
