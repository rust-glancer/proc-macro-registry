use genetic_rs::prelude::{Crossover, GenerateRandom, Mitosis, RandomlyMutable};

#[derive(Clone)]
pub struct Gene(u8);

impl RandomlyMutable for Gene {
    type Context = ();

    fn mutate(&mut self, _: &(), _: f32, _: &mut impl rand::Rng) {}
}

impl Mitosis for Gene {
    type Context = ();

    fn divide(&self, _: &(), _: f32, _: &mut impl rand::Rng) -> Self {
        self.clone()
    }
}

impl Crossover for Gene {
    type Context = ();

    fn crossover(&self, _: &Self, _: &(), _: f32, _: &mut impl rand::Rng) -> Self {
        self.clone()
    }
}

impl GenerateRandom for Gene {
    fn gen_random(_: &mut impl rand::Rng) -> Self {
        Self(0)
    }
}

#[derive(Clone, RandomlyMutable, Mitosis, Crossover, GenerateRandom)]
#[mitosis(create_context(name = Division, derive(Clone)))]
pub struct Genome {
    pub gene: Gene,
}

pub fn exercise(genome: &mut Genome, other: &Genome, rng: &mut impl rand::Rng) -> Genome {
    genome.mutate(&(), 0.5, rng);
    genome.divide(&Division { gene: () }, 0.5, rng);
    genome.crossover(other, &(), 0.5, rng);
    Genome::gen_random(rng)
}
