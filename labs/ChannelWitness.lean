namespace Companion

theorem shared_implies_local {D C : Type} {active : D → Prop}
    {works : D → C → Prop}
    (shared : ∃ c, ∀ d, active d → works d c) :
    ∀ d, active d → ∃ c, works d c := by
  obtain ⟨c, guarantee⟩ := shared
  intro d hd
  exact ⟨c, guarantee d hd⟩

theorem diagonal_local : ∀ d : Bool, ∃ c : Bool, d = c :=
  fun d => ⟨d, rfl⟩

theorem diagonal_not_shared : ¬ (∃ c : Bool, ∀ d : Bool, d = c) := by
  intro shared
  obtain ⟨c, guarantee⟩ := shared
  have clash : false = true := (guarantee false).trans (guarantee true).symm
  exact Bool.noConfusion clash

#print axioms shared_implies_local
#print axioms diagonal_not_shared

end Companion
