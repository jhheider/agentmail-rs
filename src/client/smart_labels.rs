use crate::client::NoBody;
use crate::client::scope::{Scoped, SmartLabels};
use crate::{Error, types::*};

impl<S: SmartLabels> Scoped<'_, S> {
    /// GET `{scope}/smart-labels`, the labels this level defines and what it
    /// inherits.
    pub async fn get_smart_labels(&self) -> Result<SmartLabelsConfig, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/smart-labels", self.base()),
                &[],
                None::<&NoBody>,
            )
            .await
    }

    /// PUT `{scope}/smart-labels`, replace this level's smart labels.
    pub async fn update_smart_labels(
        &self,
        labels: UpdateSmartLabels,
    ) -> Result<SmartLabelsConfig, Error> {
        self.client
            .request(
                reqwest::Method::PUT,
                &format!("{}/smart-labels", self.base()),
                &[],
                Some(&labels),
            )
            .await
    }

    /// DELETE `{scope}/smart-labels`, remove this level's smart labels. Labels
    /// already added to messages stay.
    pub async fn delete_smart_labels(&self) -> Result<SmartLabelsConfig, Error> {
        self.client
            .request(
                reqwest::Method::DELETE,
                &format!("{}/smart-labels", self.base()),
                &[],
                None::<&NoBody>,
            )
            .await
    }
}
