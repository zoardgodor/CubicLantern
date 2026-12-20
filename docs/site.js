const setupCopy={
  en:{
    java:'Java servers include Vanilla, Paper/Purpur, and the mod-ready Fabric, Forge, or NeoForge options.',
    bedrock:'Bedrock Edition runs with its default UDP setup.',
    pumpkin:'PumpkinMC is a lightweight server option for running Minecraft on older hardware.',
    playit:'Playit keeps a stable address. Its free plan can have higher latency, while a subscription suits long-running servers.',
    pinggy:'Pinggy needs no account and offers three free tunnels at once. Its address changes every 60 minutes, so it fits short sessions.'
  },
  hu:{
    java:'A Java-szerverek között megtalálható a Vanilla, a Paper/Purpur, valamint a modokhoz készült Fabric, Forge és NeoForge.',
    bedrock:'A Bedrock Edition az alapértelmezett UDP-beállítással fut.',
    pumpkin:'A PumpkinMC könnyű szerveropció Minecraft futtatásához régebbi gépeken.',
    playit:'A Playit stabil címet tart. Az ingyenes csomag késleltetése nagyobb lehet, az előfizetés pedig hosszabb ideig futó szerverekhez illik.',
    pinggy:'A Pinggyhez nem kell fiók, és egyszerre három ingyenes tunnelt kínál. A címe 60 percenként változik, ezért rövid alkalmakra illik.'
  }
};

const finder=document.getElementById('setup-finder');
if(finder){
  const selected={server:'java',tunnel:'playit'};
  const result=document.getElementById('setup-result');
  const render=()=>{
    const language=document.documentElement.lang==='hu'?'hu':'en';
    result.textContent=setupCopy[language][selected.server]+' '+setupCopy[language][selected.tunnel];
  };
  finder.addEventListener('click',event=>{
    const choice=event.target.closest('.setup-choice');
    if(!choice)return;
    selected[choice.dataset.group]=choice.dataset.value;
    finder.querySelectorAll(`.setup-choice[data-group="${choice.dataset.group}"]`).forEach(button=>{
      button.setAttribute('aria-pressed',String(button===choice));
    });
    render();
  });
  document.getElementById('language').addEventListener('click',render);
  render();
}

const pageLanguage=document.getElementById('page-language');
if(pageLanguage){
  pageLanguage.addEventListener('click',()=>{
    const language=document.documentElement.lang==='en'?'hu':'en';
    document.documentElement.lang=language;
    pageLanguage.textContent=language==='en'?'Magyar':'English';
  });
}
