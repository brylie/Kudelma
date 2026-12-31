//! The inputs that only some choices use (`docs/design/cables-set-a-choice.md`):
//! what each module says of them is what it plays.

use super::lists::ASLEEP;
use super::*;
use kudelma_core::InputChoices;

/// The inputs with a cable, by index.
type Plugged = Vec<usize>;

/// The ways to wire a module with a cable in `input`: alone, with one other,
/// with all, and with all but one or two.
fn wirings(input: usize, count: usize) -> Vec<Plugged> {
    let others = || (0..count).filter(move |&other| other != input);
    let without = |a: usize, b: usize| (0..count).filter(|&other| other != a && other != b).collect();
    let mut ways: Vec<Plugged> = vec![(0..count).collect(), vec![input]];
    for a in others() {
        ways.push(vec![input, a]);
        ways.extend(others().filter(|&b| b >= a).map(|b| without(a, b)));
    }
    ways
}

/// A choice that is not the default, if any, and where the numbers stand.
type Setting = (Option<(ParamKey, f32)>, Numbers);

/// `descriptor` in a setting, with a cable in each input of `plugged`.
fn wired(
    descriptor: &'static ModuleDescriptor,
    (option, numbers): Setting,
    feed: Feed,
    plugged: impl Iterator<Item = usize>,
) -> Harness {
    let case = Case {
        feed,
        cabled: Cabled::All,
        numbers,
        option,
    };
    let keys: Vec<InputKey> = descriptor.input_keys().collect();
    plugged.fold(uncabled(descriptor, case), |h, index| {
        cable(h, keys[index], feed, index)
    })
}

/// What a module plays in one setting, by the signal and the inputs with a cable.
/// Many wirings of one input are wirings of another too, so each is played once.
struct Played {
    descriptor: &'static ModuleDescriptor,
    setting: Setting,
    /// A hash of the bits of every output.
    prints: HashMap<(usize, Plugged), u64>,
}

impl Played {
    fn new(descriptor: &'static ModuleDescriptor, setting: Setting) -> Self {
        Self {
            descriptor,
            setting,
            prints: HashMap::new(),
        }
    }

    /// The hash of what the module plays on signal `feed` of [`FEEDS`] with a cable
    /// in each input of `plugged`.
    fn print(&mut self, feed: usize, mut plugged: Plugged) -> u64 {
        plugged.sort_unstable();
        let (descriptor, setting) = (self.descriptor, self.setting);
        *self.prints.entry((feed, plugged)).or_insert_with_key(|(_, plugged)| {
            let render = wired(descriptor, setting, FEEDS[feed], plugged.iter().copied()).render();
            // FNV-1a over pairs of samples: a library hasher took a fifth of the test.
            let bits = |pair: &[f32]| pair.iter().fold(0, |bits, x| bits << 32 | u64::from(x.to_bits()));
            let pairs = render.outputs().iter().flat_map(|output| output.chunks(2));
            pairs.map(bits).fold(0xcbf2_9ce4_8422_2325, |hash: u64, bits| {
                (hash ^ bits).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
            })
        })
    }

    /// Whether a cable in `input` changes an output, however the module is wired.
    fn is_heard(&mut self, input: usize) -> bool {
        wirings(input, self.descriptor.inputs.len()).into_iter().any(|way| {
            (0..FEEDS.len()).any(|feed| {
                let without = way.iter().copied().filter(|&index| index != input).collect();
                self.print(feed, way.clone()) != self.print(feed, without)
            })
        })
    }
}

/// The signals that a cable is tried with.
const FEEDS: [Feed; 3] = [Feed::Ramp, Feed::Slow, Feed::Fast];

/// The inputs of `descriptor` that not every choice uses, with the parameter.
fn chosen(descriptor: &'static ModuleDescriptor) -> impl Iterator<Item = (ParamKey, InputChoices)> {
    descriptor
        .param_keys()
        .flat_map(|key| key.spec().options.input_choices.iter().map(move |needs| (key, *needs)))
}

/// The place of the input that `needs` names.
fn place(descriptor: &ModuleDescriptor, needs: InputChoices) -> usize {
    let mut inputs = descriptor.inputs.iter();
    inputs.position(|input| input.name == needs.input).unwrap()
}

/// The modules with an input that not every choice uses.
fn choosers() -> Vec<&'static ModuleDescriptor> {
    kudelma_modules::registry()
        .browsable()
        .filter(|descriptor| chosen(descriptor).next().is_some())
        .collect()
}

in_parts!(
    /// An input that changes nothing on a module as it is added, however it
    /// is wired, names the choices that use it, so a new cable wakes it, or
    /// is on a list with the reason. A listed one that does work comes off.
    a_new_cable_is_heard,
    |part| {
        let registry = kudelma_modules::registry();
        let of_the_engine = |d: &ModuleDescriptor| OF_THE_ENGINE.iter().any(|(module, _)| module.id == d.id);
        let mut wrong = Vec::new();
        for descriptor in in_part(registry.browsable().filter(|d| !of_the_engine(d)), part) {
            let mut played = Played::new(descriptor, (None, Numbers::Default));
            for (index, key) in descriptor.input_keys().enumerate() {
                let is_listed = IDLE_INPUTS.iter().chain(ASLEEP).any(|(listed, _)| *listed == key);
                let wakes = descriptor
                    .choices_for_input(index)
                    .is_some_and(|(param, choices)| !choices.contains(&(descriptor.params[param].default as u32)));
                if played.is_heard(index) == (is_listed || wakes) {
                    let name = key.name();
                    wrong.push(format!("{} {name}: listed {is_listed}, wakes {wakes}", descriptor.id));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
);

in_parts!(
    /// Each choice that an input names uses it, and no other choice does.
    an_input_is_heard_under_its_choices_only,
    |part| {
        let modules = choosers();
        assert_eq!(modules.len(), 13);
        let cases = modules.into_iter().flat_map(|descriptor| {
            chosen(descriptor).flat_map(move |(key, needs)| {
                (0..key.spec().options.choices.len() as u32).map(move |choice| (descriptor, key, needs, choice))
            })
        });
        let mut wrong = Vec::new();
        for (descriptor, key, needs, choice) in in_part(cases, part) {
            let heard = [Numbers::Default, Numbers::Moved].into_iter().any(|numbers| {
                let setting = (Some((key, choice as f32)), numbers);
                Played::new(descriptor, setting).is_heard(place(descriptor, needs))
            });
            if heard != needs.choices.contains(&choice) {
                wrong.push(format!("{} {} at {choice}: heard {heard}", descriptor.id, needs.input));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
);

/// `descriptor` at `choice` of `key` and at `tempo`, with a cable in all but
/// the phase, the reset, and `empty`. With `silent`, a cable with no clock is
/// there.
fn on(descriptor: &'static ModuleDescriptor, (key, choice): (ParamKey, u32), empty: usize, silent: bool) -> Harness {
    let is_plugged = |&index: &usize| index != empty && !matches!(descriptor.inputs[index].name, "phase" | "reset");
    let plugged = (0..descriptor.inputs.len()).filter(is_plugged);
    let harness = wired(
        descriptor,
        (Some((key, choice as f32)), Numbers::Default),
        Feed::Ramp,
        plugged,
    );
    let input = descriptor.input_keys().nth(empty).unwrap();
    if silent {
        harness.input(input, Signal::from_fn(|_| 0.0))
    } else {
        harness
    }
}

/// With no cable in Clock, a module on Clock plays what it plays on the
/// choice that follows the song, bit for bit, and moves with the tempo. A
/// cable with no clock on it stops that.
#[test]
fn an_empty_clock_follows_the_song() {
    let mut count = 0;
    for descriptor in choosers() {
        for (key, needs) in chosen(descriptor) {
            let Some((plays_as, _)) = needs.empty else { continue };
            count += 1;
            let (id, input) = (descriptor.id, place(descriptor, needs));
            let slower = kudelma_core::TransportSettings {
                tempo: 170.0,
                ..playing_short_bar()
            };
            for &choice in needs.choices {
                let empty = on(descriptor, (key, choice), input, false);
                let song = on(descriptor, (key, plays_as), input, false);
                assert!(!differ(&empty.render(), &song.render()), "{id} at {choice}");
                assert!(
                    differ(&empty.render(), &empty.transport(slower).render()),
                    "{id}: tempo"
                );
                let silent = on(descriptor, (key, choice), input, true);
                assert!(
                    !differ(&silent.render(), &silent.transport(slower).render()),
                    "{id}: silent"
                );
            }
        }
    }
    assert_eq!(count, 7);
}
