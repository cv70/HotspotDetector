use crate::domain::topic::domain::TopicDomain;
use crate::domain::trend::domain::TrendDomain;
use crate::domain::alert::domain::AlertDomain;
use crate::domain::source::domain::SourceDomain;

#[derive(Clone)]
pub struct AppState {
    pub topic_domain: TopicDomain,
    pub trend_domain: TrendDomain,
    pub alert_domain: AlertDomain,
    pub source_domain: SourceDomain,
}
