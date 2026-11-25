use crate::evidence::FailureText;
use crate::recipes;
use crate::{Confidence, Diagnostic, Evidence, Message, Outcome};

pub(crate) fn diagnose_outcome(e: &Evidence, _text: &FailureText) -> Option<Diagnostic> {
    let mut d = recipes::base(e);
    if e.context.outcome == Some(Outcome::Cancelled) {
        d.code = "diag.cancelled".into();
        d.confidence = Confidence::Confirmed;
        d.title.key = "diag.title.cancelled".into();
        return Some(d);
    }
    let partial = e.context.outcome == Some(Outcome::Partial)
        || e.context
            .counts
            .as_ref()
            .is_some_and(|c| c.failed > 0 && (c.succeeded > 0 || c.skipped > 0));
    if partial {
        d.code = "diag.partial_failure".into();
        d.confidence = Confidence::Confirmed;
        d.title.key = if e.context.counts.is_some() {
            "diag.title.partialCounts"
        } else {
            "diag.title.partial"
        }
        .into();
        d.steps.push(Message::new("diag.step.failedItems"));
        if e.retry_safe() {
            d.steps.push(Message::new("diag.step.retryFailed"));
        }
        recipes::support(e, &mut d);
        return Some(d);
    }
    if e.context.outcome == Some(Outcome::Succeeded)
        && !e.context.counts.as_ref().is_some_and(|c| c.failed > 0)
    {
        d.code = "diag.recovered".into();
        d.confidence = Confidence::Confirmed;
        d.title.key = "diag.title.recovered".into();
        return Some(d);
    }
    None
}
