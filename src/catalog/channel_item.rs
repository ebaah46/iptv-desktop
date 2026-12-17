use libcore::domain::{Channel, Logo};
use qtbridge::QModelItem;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A channel together with its associated logo, as consumed by the UI layer.
/// This object is used by the ChannelList.
/// We prefer this approach of creating ModelItem elements because, Channel data
/// could exist beyond tens of thousands. So having multiple copies of channellists
/// is not cheap.
#[derive(Debug, Default, Clone)]
pub struct ChannelItem {
    channel: Option<Arc<Channel>>,
    logo: Option<Arc<Logo>>,
    has_logo: bool,
    is_favorite: bool,
    has_guide: bool,
}

impl ChannelItem {
    /// Pairs every channel with its logo (when one exists) in `O(channels + logos)`.
    ///
    /// Logos are indexed by channel id once, so each channel costs a single
    /// hash lookup instead of a nested scan. Channels without a matching logo
    /// are still included, with `logo: None` and `has_logo == false`.
    ///
    /// `favorite_ids` is used only to populate the cached `is_favorite` flag;
    /// the set is not retained by the item.
    pub fn from_channels(
        channels: impl IntoIterator<Item = Arc<Channel>>,
        logos: &[Arc<Logo>],
        favorite_ids: &HashSet<&str>,
        has_guide: impl Fn(&str) -> bool,
    ) -> Vec<Self> {
        let mut logo_by_channel: HashMap<&str, &Arc<Logo>> = HashMap::with_capacity(logos.len());
        for logo in logos {
            // Last logo wins if a channel has duplicates, matching the old
            // `HashMap::insert` behaviour in the Iced frontend.
            logo_by_channel.insert(logo.channel.as_str(), logo);
        }

        let channels = channels.into_iter();
        let (lower_bound, _) = channels.size_hint();
        let mut items = Vec::with_capacity(lower_bound);

        for channel in channels {
            let logo = logo_by_channel.get(channel.id.as_str()).copied().cloned();
            let is_favorite = favorite_ids.contains(channel.id.as_str());
            let has_guide = has_guide(channel.id.as_str());
            let item = match logo {
                Some(logo) => Self::from_parts(channel, Some(logo), is_favorite, has_guide),
                None => Self::from_parts(channel, None, is_favorite, has_guide),
            };
            items.push(item);
        }

        items
    }

    /// The channel id, when the item is backed by a channel.
    pub fn id(&self) -> Option<&str> {
        self.channel.as_ref().map(|channel| channel.id.as_str())
    }

    /// Whether this channel is currently a favorite.
    pub fn is_favorite(&self) -> bool {
        self.is_favorite
    }

    /// Updates the cached favorite state without touching the channel data.
    pub fn set_favorite(&mut self, is_favorite: bool) {
        self.is_favorite = is_favorite;
    }

    fn from_parts(
        channel: Arc<Channel>,
        logo: Option<Arc<Logo>>,
        is_favorite: bool,
        has_guide: bool,
    ) -> Self {
        let has_logo = logo.as_ref().is_some_and(|logo| !logo.url.is_empty());

        Self {
            channel: Some(channel),
            logo,
            has_logo,
            is_favorite,
            has_guide,
        }
    }
}

impl QModelItem for ChannelItem {
    // 1. Map slot types to match the exact types stored in your Arc fields
    // so we can return references directly without cloning.
    type T0 = String; // id
    type T1 = String; // name
    type T2 = Vec<String>; // alt_names
    type T3 = Vec<String>; // category_ids
    type T4 = String; // country_code
    type T5 = bool; // is_nsfw
    type T6 = String; // website
    type T7 = String; // network
    type T8 = String; // logo_url
    type T9 = String; // logo_format
    type T10 = u32; // logo_width
    type T11 = u32; // logo_height
    type T12 = bool; // has_logo (cached)
    type T13 = bool; // is_favorite (cached)
    type T14 = bool; // has_guide (cached)

    // 2. Zero-allocation getters: return references straight into the Arc<Channel> / Arc<Logo>
    fn get0(&self) -> Option<&Self::T0> {
        self.channel.as_ref().map(|c| &c.id)
    }
    fn get1(&self) -> Option<&Self::T1> {
        self.channel.as_ref().map(|c| &c.name)
    }
    fn get2(&self) -> Option<&Self::T2> {
        self.channel.as_ref().map(|c| &c.alt_names)
    }
    fn get3(&self) -> Option<&Self::T3> {
        self.channel.as_ref().map(|c| &c.category_ids)
    }
    fn get4(&self) -> Option<&Self::T4> {
        self.channel.as_ref().map(|c| &c.country_code)
    }
    fn get5(&self) -> Option<&Self::T5> {
        self.channel.as_ref().map(|c| &c.is_nsfw)
    }
    fn get6(&self) -> Option<&Self::T6> {
        self.channel.as_ref().map(|c| &c.website)
    }
    fn get7(&self) -> Option<&Self::T7> {
        self.channel.as_ref().map(|c| &c.network)
    }
    fn get8(&self) -> Option<&Self::T8> {
        self.logo.as_ref().map(|l| &l.url)
    }
    fn get9(&self) -> Option<&Self::T9> {
        self.logo.as_ref().map(|l| &l.format)
    }
    fn get10(&self) -> Option<&Self::T10> {
        self.logo.as_ref().map(|l| &l.width)
    }
    fn get11(&self) -> Option<&Self::T11> {
        self.logo.as_ref().map(|l| &l.height)
    }

    fn get12(&self) -> Option<&Self::T12> {
        Some(&self.has_logo)
    }

    fn get13(&self) -> Option<&Self::T13> {
        Some(&self.is_favorite)
    }

    fn get14(&self) -> Option<&Self::T14> {
        Some(&self.has_guide)
    }

    // The role id MUST match the `getN` slot index: `QModelItem::get_role`
    // dispatches on 0..=14.
    fn role_names() -> HashMap<i32, String> {
        let mut map = HashMap::new();
        map.insert(0, "id".to_string());
        map.insert(1, "name".to_string());
        map.insert(2, "altNames".to_string());
        map.insert(3, "categoryIds".to_string());
        map.insert(4, "countryCode".to_string());
        map.insert(5, "isNsfw".to_string());
        map.insert(6, "website".to_string());
        map.insert(7, "network".to_string());
        map.insert(8, "logoUrl".to_string());
        map.insert(9, "logoFormat".to_string());
        map.insert(10, "logoWidth".to_string());
        map.insert(11, "logoHeight".to_string());
        map.insert(12, "hasLogo".to_string());
        map.insert(13, "isFavorite".to_string());
        map.insert(14, "hasGuide".to_string());
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(id: &str) -> Arc<Channel> {
        Arc::new(Channel {
            id: id.to_string(),
            name: format!("Channel {id}"),
            alt_names: Vec::new(),
            category_ids: Vec::new(),
            country_code: "US".to_string(),
            is_nsfw: false,
            launched: None,
            closed: None,
            website: String::new(),
            network: String::new(),
        })
    }

    #[test]
    fn from_channels_marks_favorites() {
        let favorites: HashSet<&str> = ["b"].into_iter().collect();

        let items =
            ChannelItem::from_channels(vec![channel("a"), channel("b")], &[], &favorites, |_| {
                false
            });

        assert_eq!(items.len(), 2);
        assert!(!items[0].is_favorite());
        assert!(items[1].is_favorite());
    }

    #[test]
    fn from_channels_marks_guide_availability() {
        let items = ChannelItem::from_channels(
            vec![channel("a"), channel("b")],
            &[],
            &HashSet::new(),
            |id| id == "b",
        );

        assert!(!items[0].has_guide);
        assert!(items[1].has_guide);
    }
}
