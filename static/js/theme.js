try{var t=localStorage.getItem("kz-theme");if(t==="light"||t==="dark"){var d=document.documentElement;d.setAttribute("data-theme",t);d.setAttribute("data-theme-mode",t)}}catch(e){}
try{var s=localStorage.getItem("kz-size");if(s==="s"||s==="l")document.documentElement.setAttribute("data-size",s)}catch(e){}
try{if(location.hash!=="#latest"&&localStorage.getItem("kz-rec")!=="off"&&((localStorage.getItem("kz-hist")||"[]")!=="[]"||localStorage.getItem("kz-user")))document.documentElement.classList.add("fy-wait")}catch(e){}
